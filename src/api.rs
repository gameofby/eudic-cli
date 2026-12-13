use std::env;
use std::time::Duration;

use anyhow::{Context, Result, ensure};
use reqwest::blocking::{Client, RequestBuilder};
use reqwest::header::{AUTHORIZATION, HeaderMap, HeaderValue};
use reqwest::{Method, StatusCode, Url, redirect::Policy};
use serde_json::Value;

const DEFAULT_ORIGIN: &str = "https://api.frdic.com";

pub struct Api {
    client: Client,
    origin: Url,
}

impl Api {
    pub fn from_env() -> Result<Self> {
        let token = env::var("EUDIC_API_TOKEN")
            .context("Set EUDIC_API_TOKEN to your Eudic authorization token")?;
        let token = token.trim();
        let token = token.strip_prefix("NIS ").unwrap_or(token).trim();
        ensure!(!token.is_empty(), "EUDIC_API_TOKEN is empty");
        let mut authorization = HeaderValue::from_str(&format!("NIS {token}"))
            .context("EUDIC_API_TOKEN contains invalid header characters")?;
        authorization.set_sensitive(true);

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

        let mut headers = HeaderMap::new();
        headers.insert(AUTHORIZATION, authorization);
        let client = Client::builder()
            .default_headers(headers)
            .user_agent(concat!("eudic-cli/", env!("CARGO_PKG_VERSION")))
            .timeout(Duration::from_secs(30))
            .redirect(Policy::none())
            .build()
            .context("Cannot create the HTTP client")?;
        Ok(Self { client, origin })
    }

    pub fn get(&self, resource: &str, query: &[(&str, &str)]) -> Result<Option<Value>> {
        let url = self.endpoint(resource)?;
        Self::send(self.client.get(url).query(query))
    }

    pub fn write(&self, method: Method, resource: &str, body: Value) -> Result<Option<Value>> {
        let url = self.endpoint(resource)?;
        Self::send(self.client.request(method, url).json(&body))
    }

    fn endpoint(&self, resource: &str) -> Result<Url> {
        Ok(self
            .origin
            .join(&format!("/api/open/v1/studylist/{resource}"))?)
    }

    fn send(request: RequestBuilder) -> Result<Option<Value>> {
        let response = request
            .send()
            .map_err(reqwest::Error::without_url)
            .context("Eudic request failed")?;
        let status = response.status();
        ensure!(status.is_success(), "Eudic returned HTTP {status}");
        if status == StatusCode::NO_CONTENT {
            return Ok(None);
        }
        let json = response
            .json()
            .map_err(reqwest::Error::without_url)
            .context("Cannot read the Eudic JSON response")?;
        Ok(Some(json))
    }
}
