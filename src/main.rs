mod commands;
mod env_file;

use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "eman", about = "A CLI tool for managing .env files")]
struct Cli {
    /// Target a specific env file (default: .env)
    #[arg(short, long, global = true)]
    file: Option<String>,

    /// Operate in a specific directory
    #[arg(short, long, global = true)]
    dir: Option<PathBuf>,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Create a new .env file (auto-detects templates)
    Init {
        /// Use a specific template file
        #[arg(long)]
        from: Option<String>,

        /// Create an empty .env even if templates exist
        #[arg(long)]
        empty: bool,
    },

    /// Set one or more variables (KEY=VALUE ...)
    Set {
        /// One or more KEY=VALUE pairs
        #[arg(required = true)]
        pairs: Vec<String>,
    },

    /// Get a variable's value (masked by default)
    Get {
        /// The variable name
        key: String,

        /// Reveal the actual value
        #[arg(short, long)]
        reveal: bool,
    },

    /// List all variable names
    List,

    /// Remove a variable
    Rm {
        /// The variable name to remove
        key: String,
    },

    /// Pull .env files from main repo into current worktree
    Pull {
        /// Only copy .env files from the repo root
        #[arg(long)]
        root_only: bool,

        /// Preview what would be copied without copying
        #[arg(long)]
        dry_run: bool,
    },

    /// Push .env files from main repo to worktree(s)
    Push {
        /// Target worktree path (or "all" for every worktree)
        target: String,

        /// Only copy .env files from the repo root
        #[arg(long)]
        root_only: bool,

        /// Preview what would be copied without copying
        #[arg(long)]
        dry_run: bool,
    },
}

fn main() {
    let cli = Cli::parse();

    let base_dir = cli.dir.unwrap_or_else(|| PathBuf::from("."));
    let env_filename = cli.file.unwrap_or_else(|| ".env".to_string());

    let result = match cli.command {
        Commands::Init { from, empty } => commands::init::run(&base_dir, &env_filename, from, empty),
        Commands::Set { pairs } => commands::set::run(&base_dir, &env_filename, &pairs),
        Commands::Get { key, reveal } => commands::get::run(&base_dir, &env_filename, &key, reveal),
        Commands::List => commands::list::run(&base_dir, &env_filename),
        Commands::Rm { key } => commands::rm::run(&base_dir, &env_filename, &key),
        Commands::Pull { root_only, dry_run } => commands::sync::pull(root_only, dry_run),
        Commands::Push { target, root_only, dry_run } => commands::sync::push(&target, root_only, dry_run),
    };

    if let Err(e) = result {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}
