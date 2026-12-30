use app::bootstrap::App;
use app::cli::Args;
use clap::Parser;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    let args = Args::parse();
    let app = App::init(&args)?;

    args.command().run(&app).await
}
