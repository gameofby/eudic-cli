use anyhow::Result;
use reqwest::Method;
use serde_json::{Value, json};

use crate::cli::StudylistAction;
use crate::client::EudicClient;

pub(crate) fn execute(action: StudylistAction, language: &str) -> Result<Option<Value>> {
    let api = EudicClient::from_env()?;
    match action {
        StudylistAction::List => api.get("category", &[("language", language)]),
        StudylistAction::Create { name } => api.write(
            Method::POST,
            "category",
            json!({"language": language, "name": name}),
        ),
        StudylistAction::Rename { id, name } => api.write(
            Method::PATCH,
            "category",
            json!({"id": id, "language": language, "name": name}),
        ),
        StudylistAction::Delete { id, name } => api.write(
            Method::DELETE,
            "category",
            json!({"id": id, "language": language, "name": name}),
        ),
    }
}
