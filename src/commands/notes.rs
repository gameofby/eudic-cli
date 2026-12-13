use anyhow::Result;
use reqwest::Method;
use serde_json::{Value, json};

use super::get_page;
use crate::cli::NoteAction;
use crate::client::EudicClient;

pub(crate) fn execute(action: NoteAction, language: &str) -> Result<Option<Value>> {
    let api = EudicClient::from_env()?;
    match action {
        NoteAction::List { pagination } => {
            get_page(&api, "notes", vec![("language", language)], pagination)
        }
        NoteAction::Get { word } => api.get("note", &[("language", language), ("word", &word)]),
        NoteAction::Save { word, note } => api.write(
            Method::POST,
            "note",
            json!({"language": language, "word": word, "note": note}),
        ),
        NoteAction::Delete { word } => api.write(
            Method::DELETE,
            "note",
            json!({"language": language, "word": word}),
        ),
    }
}
