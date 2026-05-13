#[cfg(feature = "ai")]
use std::io::Write;
use std::path::Path;

#[cfg(feature = "ai")]
use codefold_ai::config::merge::{
    load_ai_settings, render_default_settings, render_settings, resolve_config_path,
};
#[cfg(feature = "ai")]
use codefold_ai::merge_ai_outputs;
#[cfg(feature = "ai")]
use codefold_ai::model::response::AiOutput;
#[cfg(feature = "ai")]
use codefold_ai::provider::client::{AiClient, MockAiClient, SequenceMockAiClient};
#[cfg(feature = "ai")]
use codefold_ai::provider::config::{AiProvider, ProviderConfig};
#[cfg(feature = "ai")]
use codefold_ai::provider::credentials::{
    credential_status, resolve_credential, ApiKey, CredentialStore, KeyringCredentialStore,
};
#[cfg(feature = "ai")]
use codefold_ai::provider::genai_client::GenaiClient;
use codefold_core::filter::rule::FilterRule;
use codefold_core::model::range::LineRange;
use codefold_core::model::request::parse_pocket_ids;
use codefold_core::{fold_file, CodefoldError, FoldRequest, FoldResponse};

#[cfg(feature = "ai")]
use crate::cli::{AiCommands, AiConfigCommands};
use crate::cli::{Cli, Commands};

#[cfg(not(feature = "ai"))]
const AI_UNAVAILABLE: &str =
    "AI support is not included in this binary. Rebuild with --features ai or run just install-ai.";

pub enum CommandResult {
    Fold {
        response: Box<FoldResponse>,
        #[cfg(feature = "ai")]
        ai: Option<Box<AiOutput>>,
    },
    #[cfg(feature = "ai")]
    Message(String),
}

#[derive(Debug, thiserror::Error)]
pub enum CliError {
    #[error(transparent)]
    Core(#[from] CodefoldError),
    #[cfg(feature = "ai")]
    #[error(transparent)]
    Ai(#[from] codefold_ai::error::AiError),
    #[error("{message}")]
    Usage { message: String },
    #[cfg(feature = "ai")]
    #[error("failed to read hidden input: {message}")]
    HiddenInput { message: String },
}

pub fn execute(cli: Cli) -> Result<CommandResult, CliError> {
    if let Some(command) = &cli.command {
        return execute_command(command, cli.config.as_deref());
    }

    execute_fold(cli)
}

fn execute_fold(cli: Cli) -> Result<CommandResult, CliError> {
    if cli.ai_label || cli.ask.is_some() {
        #[cfg(feature = "ai")]
        reject_ai_raw_retrieval(&cli)?;
        #[cfg(not(feature = "ai"))]
        return Err(ai_unavailable());
    }

    let filters = collect_filters(&cli);
    let file = cli.file.clone().ok_or_else(|| CliError::Usage {
        message: "missing file".to_owned(),
    })?;
    let mut request = FoldRequest::new(file);
    request.depth = cli.depth;
    request.line_numbers = cli.line_numbers;
    request.max_chars = cli.max_chars;

    if let Some(ids) = &cli.get {
        request.get_ids = parse_pocket_ids(ids)?;
    }

    if let Some(ids) = &cli.inline {
        request.inline_ids = parse_pocket_ids(ids)?;
    }

    if let Some(range) = &cli.range {
        request.range = Some(LineRange::parse(range)?);
    }

    request.filters = filters;

    let response = fold_file(&request)?;
    #[cfg(feature = "ai")]
    let ai = if cli.ai_label || cli.ask.is_some() {
        Some(run_ai(&cli, &response)?)
    } else {
        None
    };

    Ok(CommandResult::Fold {
        response: Box::new(response),
        #[cfg(feature = "ai")]
        ai: ai.map(Box::new),
    })
}

fn execute_command(
    command: &Commands,
    config_path: Option<&Path>,
) -> Result<CommandResult, CliError> {
    #[cfg(not(feature = "ai"))]
    {
        let _ = (command, config_path);
        Err(ai_unavailable())
    }

    #[cfg(feature = "ai")]
    match command {
        Commands::Ai(ai) => {
            let store = KeyringCredentialStore;
            match &ai.command {
                AiCommands::Login(args) => ai_login(args.provider.as_deref(), config_path, &store),
                AiCommands::Status(args) => {
                    ai_status(args.provider.as_deref(), config_path, &store)
                }
                AiCommands::Logout(args) => {
                    ai_logout(args.provider.as_deref(), config_path, &store)
                }
                AiCommands::Config(args) => ai_config(&args.command, config_path),
            }
        }
    }
}

#[cfg(not(feature = "ai"))]
fn ai_unavailable() -> CliError {
    CliError::Usage {
        message: AI_UNAVAILABLE.to_owned(),
    }
}

#[cfg(feature = "ai")]
fn ai_login(
    provider: Option<&str>,
    config_path: Option<&Path>,
    store: &dyn CredentialStore,
) -> Result<CommandResult, CliError> {
    let provider = prompt_provider_if_missing(provider)?;
    let mut settings = load_ai_settings(config_path)?;
    if let Some(provider) = provider {
        settings.provider = AiProvider::parse(&provider)?;
    }
    let config = ProviderConfig::from_settings(&settings);
    println!("Provider: {}", config.provider.as_str());
    println!("Model: {}", config.model);
    let key =
        rpassword::prompt_password("Paste API key: ").map_err(|error| CliError::HiddenInput {
            message: error.to_string(),
        })?;
    store.set(config.provider, ApiKey::new(key))?;

    Ok(CommandResult::Message(format!(
        "Saved {} API key to OS credential store.",
        config.provider.title()
    )))
}

#[cfg(feature = "ai")]
fn prompt_provider_if_missing(provider: Option<&str>) -> Result<Option<String>, CliError> {
    if let Some(provider) = provider {
        return Ok(Some(provider.to_owned()));
    }

    print!("Provider [gemini]: ");
    std::io::stdout()
        .flush()
        .map_err(|error| CliError::HiddenInput {
            message: error.to_string(),
        })?;
    let mut input = String::new();
    std::io::stdin()
        .read_line(&mut input)
        .map_err(|error| CliError::HiddenInput {
            message: error.to_string(),
        })?;
    let trimmed = input.trim();
    if trimmed.is_empty() {
        Ok(Some("gemini".to_owned()))
    } else {
        Ok(Some(trimmed.to_owned()))
    }
}

#[cfg(feature = "ai")]
fn ai_status(
    provider: Option<&str>,
    config_path: Option<&Path>,
    store: &dyn CredentialStore,
) -> Result<CommandResult, CliError> {
    let mut settings = load_ai_settings(config_path)?;
    if let Some(provider) = provider {
        settings.provider = AiProvider::parse(provider)?;
    }
    let config = ProviderConfig::from_settings(&settings);
    let status = credential_status(config.provider, store)?;

    Ok(CommandResult::Message(format!(
        "AI provider: {}\nModel: {}\nAPI key: {}",
        config.provider.as_str(),
        config.model,
        status.status_line()
    )))
}

#[cfg(feature = "ai")]
fn ai_logout(
    provider: Option<&str>,
    config_path: Option<&Path>,
    store: &dyn CredentialStore,
) -> Result<CommandResult, CliError> {
    let mut settings = load_ai_settings(config_path)?;
    if let Some(provider) = provider {
        settings.provider = AiProvider::parse(provider)?;
    }
    let config = ProviderConfig::from_settings(&settings);
    store.delete(config.provider)?;

    Ok(CommandResult::Message(format!(
        "Removed {} API key from OS credential store.",
        config.provider.title()
    )))
}

#[cfg(feature = "ai")]
fn run_ai(cli: &Cli, response: &FoldResponse) -> Result<AiOutput, CliError> {
    let store = KeyringCredentialStore;
    let settings = load_ai_settings(cli.config.as_deref())?;
    let mut config = ProviderConfig::from_settings(&settings);
    let resolved = resolve_credential(config.provider, &store)?;
    config = config.with_key_source(resolved.source);
    let mock_response = std::env::var("CODEFOLD_AI_MOCK_RESPONSE").ok();
    let mock_responses = std::env::var("CODEFOLD_AI_MOCK_RESPONSES").ok();
    let client: Box<dyn AiClient> = match (config.provider, mock_responses, mock_response) {
        (_, Some(responses), _) => Box::new(SequenceMockAiClient::new(
            responses
                .split("\n---CODEFOLD-AI---\n")
                .map(str::to_owned)
                .collect(),
        )),
        (_, None, Some(response)) => Box::new(MockAiClient::new(response)),
        (AiProvider::Mock, None, None) => Box::new(MockAiClient::new(r#"{"labels":[]}"#)),
        (provider, None, None) => Box::new(GenaiClient::new(
            provider,
            config.model.clone(),
            resolved.key,
        )),
    };

    let label_output = if cli.ai_label {
        Some(codefold_ai::label_pockets(
            client.as_ref(),
            &config,
            &settings,
            response,
        ))
    } else {
        None
    };
    let ask_output = if let Some(question) = &cli.ask {
        let labels = label_output
            .as_ref()
            .map(|output| output.labels.as_slice())
            .unwrap_or(&[]);
        Some(codefold_ai::route_question(
            client.as_ref(),
            &config,
            &settings,
            response,
            question.clone(),
            labels,
        ))
    } else {
        None
    };

    Ok(merge_ai_outputs(&config, label_output, ask_output))
}

#[cfg(feature = "ai")]
fn ai_config(
    command: &AiConfigCommands,
    config_path: Option<&Path>,
) -> Result<CommandResult, CliError> {
    match command {
        AiConfigCommands::Show => {
            let settings = load_ai_settings(config_path)?;
            Ok(CommandResult::Message(render_settings(&settings)?))
        }
        AiConfigCommands::Defaults => Ok(CommandResult::Message(render_default_settings()?)),
        AiConfigCommands::Path => {
            let path = resolve_config_path(config_path)?
                .map(|path| path.display().to_string())
                .unwrap_or_else(|| "no default config path on this platform".to_owned());
            Ok(CommandResult::Message(path))
        }
    }
}

#[cfg(feature = "ai")]
fn reject_ai_raw_retrieval(cli: &Cli) -> Result<(), CliError> {
    if cli.get.is_some() {
        return Err(CliError::Usage {
            message: "--ai-label and --ask cannot be combined with --get; run AI routing first, then run --get on the suggested pockets".to_owned(),
        });
    }
    Ok(())
}

fn collect_filters(cli: &Cli) -> Vec<FilterRule> {
    let mut filters = Vec::new();

    filters.extend(cli.contains.iter().cloned().map(FilterRule::Contains));
    filters.extend(cli.starts.iter().cloned().map(FilterRule::Starts));
    filters.extend(cli.ends.iter().cloned().map(FilterRule::Ends));
    filters.extend(cli.matches.iter().cloned().map(FilterRule::Matches));
    filters.extend(cli.exclude.iter().cloned().map(FilterRule::ExcludeContains));
    filters.extend(
        cli.exclude_starts
            .iter()
            .cloned()
            .map(FilterRule::ExcludeStarts),
    );
    filters.extend(
        cli.exclude_matches
            .iter()
            .cloned()
            .map(FilterRule::ExcludeMatches),
    );

    filters
}
