mod api;
mod app;
mod db;
mod import;
mod logging;
mod stores;

use std::process::ExitCode;

use anyhow::{Context, Result, bail};
use axum::middleware;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<ExitCode> {
    dotenvy::dotenv().ok();
    let loki = logging::init()?;

    let exit_code = match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            tracing::error!(error = format!("{error:#}"), "Application failed");
            ExitCode::FAILURE
        }
    };

    if let Some(loki) = loki {
        loki.shutdown().await;
    }
    Ok(exit_code)
}

async fn run() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [] => serve().await,
        [command] if command == "migrate" => db::database::open().await.map(drop),
        [command] if command == "import-puzzles" => {
            let pool = db::database::open().await?;
            import::puzzles(&pool, false)
                .await
                .context("Puzzle import failed")
        }
        _ => bail!("Usage: lichess-puzzles [migrate | import-puzzles]"),
    }
}

async fn serve() -> Result<()> {
    let pool = db::database::open().await?;
    let listener = TcpListener::bind("0.0.0.0:3000").await?;
    tracing::info!("Server is running on http://localhost:3000");

    let app = api::router::router(app::AppState::new(pool.clone()))
        .layer(middleware::from_fn(api::request_log::log_request));
    let server = async {
        axum::serve(listener, app)
            .with_graceful_shutdown(shutdown_signal())
            .await
            .context("HTTP server failed")
    };
    let import = async {
        import::puzzles(&pool, true)
            .await
            .context("Puzzle import failed")
    };
    tokio::try_join!(server, import)?;
    Ok(())
}

async fn shutdown_signal() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};

        let mut terminate = signal(SignalKind::terminate()).expect("register SIGTERM handler");
        tokio::select! {
            _ = terminate.recv() => {},
            _ = tokio::signal::ctrl_c() => {},
        }
    }
    #[cfg(not(unix))]
    let _ = tokio::signal::ctrl_c().await;
}
