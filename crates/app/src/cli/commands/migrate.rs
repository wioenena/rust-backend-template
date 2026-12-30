use app_migration::{Migrator, MigratorTrait};
use clap::Subcommand;

use crate::bootstrap::App;

#[derive(Debug, Subcommand)]
pub enum MigrateCommands {
    /// Drop all tables, then reapply all migrations
    Fresh,
    /// Roll back all applied migrations, then reapply them
    Refresh,
    /// Roll back all applied migrations
    Reset,
    /// Show the status of all migrations
    Status,
    /// Apply pending migrations
    Up {
        /// Number of migrations to apply [default: all pending]
        #[arg(short, long)]
        steps: Option<u32>,
    },
    /// Roll back the most recently applied migrations
    Down {
        /// Number of migrations to roll back
        #[arg(short, long, default_value_t = 1)]
        steps: u32,
    },
}

impl MigrateCommands {
    /// Connects to the database and runs the selected migration command.
    ///
    /// # Errors
    ///
    /// Returns an error if the database connection or the migration fails.
    pub async fn run(&self, app: &App) -> anyhow::Result<()> {
        let db = app.connect_database().await?;

        match self {
            Self::Fresh => Migrator::fresh(&db).await?,
            Self::Refresh => Migrator::refresh(&db).await?,
            Self::Reset => Migrator::reset(&db).await?,
            Self::Status => Migrator::status(&db).await?,
            Self::Up { steps } => Migrator::up(&db, *steps).await?,
            Self::Down { steps } => Migrator::down(&db, Some(*steps)).await?,
        }

        Ok(())
    }
}
