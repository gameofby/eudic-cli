use anyhow::Result;
use reqwest::Method;
use serde_json::{Value, json};

use super::get_page;
use crate::cli::WordAction;
use crate::client::EudicClient;

pub(crate) fn execute(action: WordAction, language: &str) -> Result<Option<Value>> {
    let api = EudicClient::from_env()?;
    match action {
        WordAction::List {
            studylist_id,
            pagination,
        } => get_page(
            &api,
            "words",
            vec![("language", language), ("category_id", &studylist_id)],
            pagination,
        ),
        WordAction::Get { word } => api.get("word", &[("language", language), ("word", &word)]),
        WordAction::Save {
            word,
            star,
            context,
            category_ids,
        } => {
            let mut body = json!({"language": language, "word": word});
            if let Some(star) = star {
                body["star"] = json!(star);
            }
            if let Some(context) = context {
                body["context_line"] = json!(context);
            }
            if !category_ids.is_empty() {
                body["category_ids"] = json!(category_ids);
            }
            api.write(Method::POST, "word", body)
        }
        WordAction::Add {
            studylist_id,
            words,
        } => api.write(
            Method::POST,
            "words",
            json!({"language": language, "category_id": studylist_id, "words": words}),
        ),
        WordAction::Remove {
            studylist_id,
            words,
        } => api.write(
            Method::DELETE,
            "words",
            json!({"language": language, "category_id": studylist_id, "words": words}),
        ),
    }
}
