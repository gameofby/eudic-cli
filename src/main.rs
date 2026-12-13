mod api;
mod auth;

use std::io::{self, Write};
use std::process::ExitCode;

use anyhow::Result;
use clap::{Args, Parser, Subcommand, ValueEnum};
use reqwest::Method;
use serde_json::{Value, json};

use api::Api;

#[derive(Parser)]
#[command(version, about = "Manage Eudic studylists, words, and notes", after_help = include_str!("help.txt").trim_end())]
struct Cli {
    /// Language of the study data
    #[arg(long, global = true, value_enum, default_value = "en")]
    language: Language,
    #[command(subcommand)]
    command: Command,
}

#[derive(Clone, Copy, ValueEnum)]
enum Language {
    En,
    Fr,
    De,
    Es,
}

impl Language {
    fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Fr => "fr",
            Self::De => "de",
            Self::Es => "es",
        }
    }
}

#[derive(Subcommand)]
enum Command {
    /// Save or replace the Eudic token in macOS Keychain
    #[cfg(target_os = "macos")]
    Login,
    /// Manage studylists
    Studylists {
        #[command(subcommand)]
        action: StudylistAction,
    },
    /// Manage words in studylists
    Words {
        #[command(subcommand)]
        action: WordAction,
    },
    /// Manage notes for words
    Notes {
        #[command(subcommand)]
        action: NoteAction,
    },
}

#[derive(Subcommand)]
enum StudylistAction {
    /// List studylists
    List,
    /// Create a studylist
    Create { name: String },
    /// Rename a studylist
    Rename { id: String, name: String },
    /// Delete a studylist by ID and current name
    Delete { id: String, name: String },
}

#[derive(Args)]
struct Pagination {
    /// Page number, starting at zero
    #[arg(long, default_value_t = 0, value_parser = clap::value_parser!(i32).range(0..))]
    page: i32,
    /// Maximum number of entries per page
    #[arg(long, default_value_t = 100, value_parser = clap::value_parser!(i32).range(1..))]
    page_size: i32,
}

impl Pagination {
    fn get(self, api: &Api, resource: &str, filters: &[(&str, &str)]) -> Result<Option<Value>> {
        let page = self.page.to_string();
        let page_size = self.page_size.to_string();
        let mut query = filters.to_vec();
        query.extend([("page", page.as_str()), ("page_size", page_size.as_str())]);
        api.get(resource, &query)
    }
}

#[derive(Subcommand)]
enum WordAction {
    /// List words in a studylist
    List {
        studylist_id: String,
        #[command(flatten)]
        pagination: Pagination,
    },
    /// Get one saved word
    Get { word: String },
    /// Save one word with optional context and rating
    Save {
        word: String,
        /// Word rating
        #[arg(long, allow_negative_numbers = true)]
        star: Option<i32>,
        /// Text that contains the word
        #[arg(long)]
        context: Option<String>,
        /// Studylist ID. Repeat this option to use more than one studylist
        #[arg(long = "category-id")]
        category_ids: Vec<i64>,
    },
    /// Add one or more words to a studylist
    Add {
        studylist_id: String,
        #[arg(required = true)]
        words: Vec<String>,
    },
    /// Remove one or more words from a studylist
    Remove {
        studylist_id: String,
        #[arg(required = true)]
        words: Vec<String>,
    },
}

#[derive(Subcommand)]
enum NoteAction {
    /// List notes
    List {
        #[command(flatten)]
        pagination: Pagination,
    },
    /// Get a note for a word
    Get { word: String },
    /// Save a note for a word
    Save { word: String, note: String },
    /// Delete a note for a word
    Delete { word: String },
}

fn run(cli: Cli) -> Result<()> {
    let language = cli.language.code();
    let response = match cli.command {
        #[cfg(target_os = "macos")]
        Command::Login => return auth::keychain::login(),
        Command::Studylists { action } => {
            let api = Api::from_env()?;
            match action {
                StudylistAction::List => api.get("category", &[("language", language)])?,
                StudylistAction::Create { name } => api.write(
                    Method::POST,
                    "category",
                    json!({"language": language, "name": name}),
                )?,
                StudylistAction::Rename { id, name } => api.write(
                    Method::PATCH,
                    "category",
                    json!({"id": id, "language": language, "name": name}),
                )?,
                StudylistAction::Delete { id, name } => api.write(
                    Method::DELETE,
                    "category",
                    json!({"id": id, "language": language, "name": name}),
                )?,
            }
        }
        Command::Words { action } => {
            let api = Api::from_env()?;
            match action {
                WordAction::List {
                    studylist_id,
                    pagination,
                } => pagination.get(
                    &api,
                    "words",
                    &[("language", language), ("category_id", &studylist_id)],
                )?,
                WordAction::Get { word } => {
                    api.get("word", &[("language", language), ("word", &word)])?
                }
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
                    api.write(Method::POST, "word", body)?
                }
                WordAction::Add {
                    studylist_id,
                    words,
                } => api.write(
                    Method::POST,
                    "words",
                    json!({"language": language, "category_id": studylist_id, "words": words}),
                )?,
                WordAction::Remove {
                    studylist_id,
                    words,
                } => api.write(
                    Method::DELETE,
                    "words",
                    json!({"language": language, "category_id": studylist_id, "words": words}),
                )?,
            }
        }
        Command::Notes { action } => {
            let api = Api::from_env()?;
            match action {
                NoteAction::List { pagination } => {
                    pagination.get(&api, "notes", &[("language", language)])?
                }
                NoteAction::Get { word } => {
                    api.get("note", &[("language", language), ("word", &word)])?
                }
                NoteAction::Save { word, note } => api.write(
                    Method::POST,
                    "note",
                    json!({"language": language, "word": word, "note": note}),
                )?,
                NoteAction::Delete { word } => api.write(
                    Method::DELETE,
                    "note",
                    json!({"language": language, "word": word}),
                )?,
            }
        }
    };
    if let Some(response) = response {
        let mut stdout = io::stdout().lock();
        serde_json::to_writer_pretty(&mut stdout, &response)?;
        writeln!(stdout)?;
    }
    Ok(())
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Error: {error:#}");
            ExitCode::FAILURE
        }
    }
}
