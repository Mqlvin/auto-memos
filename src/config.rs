use serde::Deserialize;


// Stores a notes visibility, defined by the Memo app.
#[derive(Deserialize, Debug, Clone)]
pub enum MemoVisibility {
    PUBLIC,
    PROTECTED,
    PRIVATE
}

// Stores log verbosity constants.
#[derive(Deserialize, Debug, Clone, PartialEq, Eq)]
pub enum LogLevel {
    INFO, // all logs / debugging
    WARN // only warnings
} 

// Representing the config file.
#[derive(Deserialize)]
pub struct AppConfig {
    pub url: String,
    pub token: String,
    pub log_level: LogLevel,
    pub jobs: Vec<MemoJob>
}

// Representing globals from the config file.
#[derive(Deserialize, Clone)]
pub struct AppGlobals {
    pub url: String,
    pub token: String,
    pub log_level: LogLevel
}

// Representing an individual job within the config file.
#[derive(Deserialize, Clone)]
pub struct MemoJob {
    pub schedule: String,
    pub text: String,
    pub visibility: MemoVisibility
}
