use std::path::PathBuf;

use clap::{Args, Parser, Subcommand, ValueEnum};

const VERSION_HELP: &str = concat!(
    "Version: ",
    env!("CARGO_PKG_VERSION"),
    "\n\n",
    "Versioning: codefold uses SemVer (MAJOR.MINOR.PATCH). ",
    "Patch = compatible fixes/tooling/docs, minor = compatible features or pre-1.0 breaking changes, ",
    "major = post-1.0 breaking public contract changes. ",
    "See docs/VERSIONING_CONTRACT.md."
);

#[derive(Clone, Debug, Parser)]
#[command(
    name = "codefold",
    version,
    about = "Fold source files into retrievable pockets for compact AI context",
    after_long_help = VERSION_HELP
)]
pub struct Cli {
    #[arg(long, global = true)]
    pub config: Option<PathBuf>,

    #[command(subcommand)]
    pub command: Option<Commands>,

    #[arg(value_name = "FILE")]
    pub file: Option<PathBuf>,

    #[arg(long, default_value_t = 0)]
    pub depth: usize,

    #[arg(long)]
    pub get: Option<String>,

    #[arg(long)]
    pub inline: Option<String>,

    #[arg(long, allow_hyphen_values = true)]
    pub contains: Vec<String>,

    #[arg(long, allow_hyphen_values = true)]
    pub starts: Vec<String>,

    #[arg(long, allow_hyphen_values = true)]
    pub ends: Vec<String>,

    #[arg(long, allow_hyphen_values = true)]
    pub matches: Vec<String>,

    #[arg(long, allow_hyphen_values = true)]
    pub exclude: Vec<String>,

    #[arg(long = "exclude-starts", allow_hyphen_values = true)]
    pub exclude_starts: Vec<String>,

    #[arg(long = "exclude-matches", allow_hyphen_values = true)]
    pub exclude_matches: Vec<String>,

    #[arg(long)]
    pub range: Option<String>,

    #[arg(long = "max-chars")]
    pub max_chars: Option<usize>,

    #[arg(long = "line-numbers")]
    pub line_numbers: bool,

    #[arg(long, value_enum, default_value_t = OutputFormat::Text)]
    pub format: OutputFormat,

    #[arg(long = "ai-label")]
    pub ai_label: bool,

    #[arg(long)]
    pub ask: Option<String>,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, ValueEnum)]
pub enum OutputFormat {
    Text,
    Json,
}

#[derive(Clone, Debug, Subcommand)]
pub enum Commands {
    Ai(AiCli),
}

#[derive(Clone, Debug, Args)]
pub struct AiCli {
    #[command(subcommand)]
    pub command: AiCommands,
}

#[derive(Clone, Debug, Subcommand)]
pub enum AiCommands {
    Login(AiProviderArg),
    Status(AiProviderArg),
    Logout(AiProviderArg),
    Config(AiConfigCli),
}

#[derive(Clone, Debug, Args)]
pub struct AiConfigCli {
    #[command(subcommand)]
    pub command: AiConfigCommands,
}

#[derive(Clone, Debug, Subcommand)]
pub enum AiConfigCommands {
    Show,
    Defaults,
    Path,
}

#[derive(Clone, Debug, Args)]
pub struct AiProviderArg {
    #[arg(long)]
    pub provider: Option<String>,
}
