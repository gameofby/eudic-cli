use clap::{Args, Parser, Subcommand, ValueEnum};

#[derive(Debug, Parser)]
#[command(
    name = "eudic",
    version,
    about = "Manage Eudic studylists, words, and notes",
    after_help = include_str!("help.txt").trim_end()
)]
pub struct Cli {
    /// Language of the study data
    #[arg(long, global = true, value_enum, default_value = "en")]
    language: Language,

    #[command(subcommand)]
    command: Command,
}

impl Cli {
    pub(crate) fn into_parts(self) -> (Command, &'static str) {
        (self.command, self.language.code())
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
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

#[derive(Debug, Subcommand)]
pub(crate) enum Command {
    /// Manage Eudic authentication
    Auth {
        #[command(subcommand)]
        action: AuthAction,
    },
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

#[derive(Debug, Subcommand)]
pub(crate) enum AuthAction {
    /// Save or replace the Eudic token in macOS Keychain
    #[cfg(target_os = "macos")]
    Login,
    /// Check that Eudic accepts the active credential
    Status,
}

#[derive(Debug, Subcommand)]
pub(crate) enum StudylistAction {
    /// List studylists
    List,
    /// Create a studylist
    Create { name: String },
    /// Rename a studylist
    Rename { id: String, name: String },
    /// Delete a studylist by ID and current name
    Delete { id: String, name: String },
}

#[derive(Debug, Args)]
pub(crate) struct Pagination {
    /// Page number, starting at zero
    #[arg(long, default_value_t = 0, value_parser = clap::value_parser!(i32).range(0..))]
    pub(crate) page: i32,

    /// Maximum number of entries per page
    #[arg(long, default_value_t = 100, value_parser = clap::value_parser!(i32).range(1..))]
    pub(crate) page_size: i32,
}

#[derive(Debug, Subcommand)]
pub(crate) enum WordAction {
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

#[derive(Debug, Subcommand)]
pub(crate) enum NoteAction {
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
