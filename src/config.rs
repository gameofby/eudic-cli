use std::env;

use anyhow::{Context, Result, ensure};
use reqwest::Url;

const DEFAULT_ORIGIN: &str = "https://api.frdic.com";

#[derive(Debug)]
pub(crate) struct ApiConfig {
    pub(crate) origin: Url,
    pub(crate) official_origin: bool,
}

impl ApiConfig {
    pub(crate) fn from_env() -> Result<Self> {
        let origin = match env::var("EUDIC_API_BASE_URL") {
            Ok(value) => value,
            Err(env::VarError::NotPresent) => DEFAULT_ORIGIN.into(),
            Err(error) => return Err(error).context("Cannot read EUDIC_API_BASE_URL"),
        };
        let origin = Url::parse(&origin).context("Invalid EUDIC_API_BASE_URL")?;
        let loopback = matches!(origin.host_str(), Some("127.0.0.1" | "[::1]"));

        ensure!(
            (origin.scheme() == "https" || (origin.scheme() == "http" && loopback))
                && origin.has_host()
                && origin.username().is_empty()
                && origin.password().is_none()
                && origin.path() == "/"
                && origin.query().is_none()
                && origin.fragment().is_none(),
            "EUDIC_API_BASE_URL must be an HTTPS origin or an HTTP loopback origin"
        );

        let official_origin = origin.as_str() == "https://api.frdic.com/";
        Ok(Self {
            origin,
            official_origin,
        })
    }
}
