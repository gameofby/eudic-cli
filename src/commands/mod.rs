mod notes;
mod studylists;
mod words;

use anyhow::Result;
use serde_json::Value;

use crate::auth;
use crate::cli::{Command, Pagination};
use crate::client::EudicClient;

pub(crate) fn execute(command: Command, language: &str) -> Result<Option<Value>> {
    match command {
        #[cfg(target_os = "macos")]
        Command::Login => {
            auth::keychain::login()?;
            Ok(None)
        }
        Command::Studylists { action } => studylists::execute(action, language),
        Command::Words { action } => words::execute(action, language),
        Command::Notes { action } => notes::execute(action, language),
    }
}

fn get_page(
    api: &EudicClient,
    resource: &str,
    filters: Vec<(&str, &str)>,
    pagination: Pagination,
) -> Result<Option<Value>> {
    let mut query: Vec<(String, String)> = filters
        .into_iter()
        .map(|(key, value)| (key.to_owned(), value.to_owned()))
        .collect();
    query.push(("page".to_owned(), pagination.page.to_string()));
    query.push(("page_size".to_owned(), pagination.page_size.to_string()));
    let borrowed: Vec<(&str, &str)> = query
        .iter()
        .map(|(key, value)| (key.as_str(), value.as_str()))
        .collect();
    api.get(resource, &borrowed)
}
