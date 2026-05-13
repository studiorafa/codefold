use thiserror::Error;

#[derive(Debug, Error)]
pub enum AiError {
    #[error("unsupported AI provider: {provider}")]
    UnsupportedProvider { provider: String },
    #[error("AI provider requires a {provider} API key.\n\nRun:\n  codefold ai login\n\nOr set {env_var} for this shell session.")]
    MissingApiKey { provider: String, env_var: String },
    #[error("credential store error: {message}")]
    CredentialStore { message: String },
    #[error("config error in {path}: {message}")]
    ConfigFile { path: String, message: String },
    #[error("invalid config {field}={value}: {reason}")]
    InvalidConfig {
        field: String,
        value: String,
        reason: String,
    },
    #[error("AI provider error: {message}")]
    Provider { message: String },
    #[error("AI response could not be parsed.")]
    Parse,
    #[error("{message}")]
    Validation { message: String },
    #[error("AI runtime error: {message}")]
    Runtime { message: String },
}
