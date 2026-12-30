use std::path::PathBuf;

use clap::{Parser, Subcommand};

use crate::bootstrap::App;
use crate::env_vars;

use super::commands::MigrateCommands;

#[derive(Debug, Parser)]
#[command(
    version,
    about,
    long_about = None,
)]
pub struct Args {
    #[arg(
        long,
        env = env_vars::CONFIG_DIR,
        global = true,
        default_value = "config"
    )]
    config_dir: PathBuf,

    #[command(subcommand)]
    command: Commands,
}

impl Args {
    /// Returns a reference to the config dir of this [`Args`].
    #[must_use]
    pub fn config_dir(&self) -> &PathBuf {
        &self.config_dir
    }

    /// Returns a reference to the command of this [`Args`].
    #[must_use]
    pub fn command(&self) -> &Commands {
        &self.command
    }
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    Migrate {
        #[command(subcommand)]
        command: MigrateCommands,
    },
}

impl Commands {
    pub async fn run(&self, app: &App) -> anyhow::Result<()> {
        match self {
            Commands::Migrate { command } => command.run(app).await,
        }
    }
}
