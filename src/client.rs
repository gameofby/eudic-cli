use std::time::Duration;

use anyhow::{Context, Result, ensure};
use reqwest::blocking::{Client, RequestBuilder};
use reqwest::header::{AUTHORIZATION, HeaderMap};
use reqwest::{Method, StatusCode, Url, redirect::Policy};
use serde_json::Value;

use crate::auth;
use crate::config::ApiConfig;

pub(crate) struct EudicClient {
    client: Client,
    origin: Url,
}

impl EudicClient {
    pub(crate) fn from_env() -> Result<Self> {
        let config = ApiConfig::from_env()?;
        let authorization = auth::authorization(config.official_origin)?;
        let mut headers = HeaderMap::new();
        headers.insert(AUTHORIZATION, authorization);
        let client = Client::builder()
            .default_headers(headers)
            .user_agent(concat!("eudic/", env!("CARGO_PKG_VERSION")))
            .timeout(Duration::from_secs(30))
            .redirect(Policy::none())
            .build()
            .context("Cannot create the HTTP client")?;

        Ok(Self {
            client,
            origin: config.origin,
        })
    }

    pub(crate) fn get(&self, resource: &str, query: &[(&str, &str)]) -> Result<Option<Value>> {
        let url = self.endpoint(resource)?;
        Self::send(self.client.get(url).query(query))
    }

    pub(crate) fn write(
        &self,
        method: Method,
        resource: &str,
        body: Value,
    ) -> Result<Option<Value>> {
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
