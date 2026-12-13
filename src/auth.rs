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
    use std::process::Command;

    use anyhow::{Context, Result, ensure};
    use security_framework::passwords::{get_generic_password, set_generic_password};

    use super::normalize;

    // Keep the original service ID so existing installations keep working.
    const SERVICE: &str = "eudic-cli";
    const ACCOUNT: &str = "api.frdic.com";

    pub(crate) fn read() -> Result<String> {
        let bytes = get_generic_password(SERVICE, ACCOUNT)
            .context("Cannot read Eudic from Keychain. Run eudic login or set EUDIC_API_TOKEN")?;
        String::from_utf8(bytes).map_err(|_| anyhow::anyhow!("Invalid token in Keychain"))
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
        set_generic_password(SERVICE, ACCOUNT, token.as_bytes())
            .context("Cannot save the Eudic token in Keychain")?;
        eprintln!("Saved the Eudic token in macOS Keychain.");
        Ok(())
    }
}
