use std::env;

use anyhow::{Result, ensure};
use reqwest::header::HeaderValue;

fn normalize(input: &str) -> Result<&str> {
    let input = input.trim();
    let token = input.strip_prefix("NIS ").unwrap_or(input).trim();
    ensure!(
        !token.is_empty() && token != "NIS" && token.bytes().all(|byte| byte.is_ascii_graphic()),
        "Enter a valid Eudic token"
    );
    Ok(token)
}

pub(crate) fn authorization(official_origin: bool) -> Result<HeaderValue> {
    let token = match env::var("EUDIC_API_TOKEN") {
        Ok(value) => value,
        Err(env::VarError::NotPresent) => {
            #[cfg(target_os = "macos")]
            if official_origin {
                return header(&keychain::read()?);
            }
            #[cfg(not(target_os = "macos"))]
            let _ = official_origin;
            anyhow::bail!("Set EUDIC_API_TOKEN to your Eudic authorization token");
        }
        Err(_) => anyhow::bail!("Cannot read EUDIC_API_TOKEN"),
    };
    header(&token)
}

fn header(token: &str) -> Result<HeaderValue> {
    let token = normalize(token)?;
    let mut value = HeaderValue::from_str(&format!("NIS {token}"))?;
    value.set_sensitive(true);
    Ok(value)
}

#[cfg(target_os = "macos")]
pub(crate) mod keychain {
    use std::io::Write;
    use std::process::{Command, Stdio};

    use anyhow::{Context, Result, ensure};

    use super::normalize;

    // Keep the original service ID so existing installations keep working.
    const SECURITY: &str = "/usr/bin/security";
    const SERVICE: &str = "eudic-cli";
    const ACCOUNT: &str = "api.frdic.com";

    pub(crate) fn read() -> Result<String> {
        let output = Command::new(SECURITY)
            .args(["find-generic-password", "-s", SERVICE, "-a", ACCOUNT, "-w"])
            .output()
            .context(
                "Cannot read Eudic from Keychain. Run eudic auth login or set EUDIC_API_TOKEN",
            )?;
        ensure!(
            output.status.success(),
            "Cannot read Eudic from Keychain. Run eudic auth login or set EUDIC_API_TOKEN"
        );

        let raw = String::from_utf8(output.stdout).context("Invalid token in Keychain")?;
        Ok(normalize(raw.trim_end_matches(['\r', '\n']))?.to_owned())
    }

    pub(crate) fn login() -> Result<()> {
        // Capture the hidden answer through a private pipe. Never forward output.
        let result = Command::new("/usr/bin/osascript")
            .args([
                "-e",
                r#"display dialog "Paste your Eudic API token. Save it in your macOS Keychain?" with title "Eudic CLI" default answer "" with hidden answer buttons {"Cancel", "Save"} default button "Save" cancel button "Cancel""#,
                "-e",
                "return text returned of result",
            ])
            .output()
            .context("Cannot open the Eudic login dialog")?;
        ensure!(
            result.status.success(),
            "Login canceled or dialog unavailable"
        );

        let input = std::str::from_utf8(&result.stdout).context("Invalid token encoding")?;
        let token = normalize(input)?;
        let mut child = Command::new(SECURITY)
            .args([
                "add-generic-password",
                "-U",
                "-a",
                ACCOUNT,
                "-s",
                SERVICE,
                "-T",
                SECURITY,
                "-w",
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .context("Cannot save the Eudic token in Keychain")?;

        {
            let mut stdin = child
                .stdin
                .take()
                .context("Cannot send the Eudic token to Keychain")?;
            writeln!(stdin, "{token}")?;
            writeln!(stdin, "{token}")?;
        }

        let output = child
            .wait_with_output()
            .context("Cannot save the Eudic token in Keychain")?;
        ensure!(
            output.status.success(),
            "Cannot save the Eudic token in Keychain"
        );
        eprintln!("Saved the Eudic token in macOS Keychain.");
        Ok(())
    }
}
