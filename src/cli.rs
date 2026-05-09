use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};

/// contented is a tool for managing content
/// collections in a JavaScript/TypeScript
/// application codebase.
#[derive(Debug, Parser)]
pub struct Cli {
    #[command(subcommand)]
    pub cmd: RootCmd,

    /// Project root
    #[clap(long)]
    pub root_dir: Option<PathBuf>,
}

#[derive(Debug, Subcommand)]
pub enum RootCmd {
    Init(InitCmd),
    Check(CheckCmd),
    Compile(CompileCmd),
}

/// Initialize contented
#[derive(Debug, Args)]
pub struct InitCmd {
    /// Overwrite if content already exists
    #[clap(short, long, action)]
    pub force: bool,

    /// Don't add output directory to .gitignore
    #[clap(long, action)]
    pub skip_gitignore: bool,
}

/// Validate your configuration file
#[derive(Debug, Args)]
pub struct CheckCmd {
    /// Watch and re-run if config file changes
    #[clap(short, long, action)]
    pub watch: bool,
}

/// Compile your content collections
#[derive(Debug, Args)]
pub struct CompileCmd {
    /// Watch and re-run if config file or collections change
    #[clap(short, long, action)]
    pub watch: bool,
}
