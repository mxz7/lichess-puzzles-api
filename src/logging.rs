use std::time::Duration;

use anyhow::{Context, Result};
use base64::{Engine, engine::general_purpose::STANDARD};
use tokio::task::JoinHandle;
use tracing::level_filters::LevelFilter;
use tracing_loki::{BackgroundTask, BackgroundTaskController, url::Url};
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::{EnvFilter, Layer};

// tracing-loki's HTTP client has no timeout, so an unresponsive server must not block exit.
const SHUTDOWN_TIMEOUT: Duration = Duration::from_secs(5);

/// The running Loki transport. Shut it down before exiting to send any buffered logs.
pub(crate) struct Loki {
    controller: BackgroundTaskController,
    worker: JoinHandle<()>,
}

impl Loki {
    pub(crate) async fn shutdown(self) {
        let flush = async {
            self.controller.shutdown().await;
            self.worker.await
        };

        match tokio::time::timeout(SHUTDOWN_TIMEOUT, flush).await {
            Ok(Ok(())) => {}
            Ok(Err(error)) => tracing::error!(%error, "Loki log worker failed"),
            Err(_) => tracing::error!("timed out sending the remaining logs to Loki"),
        }
    }
}

/// Installs the global subscriber. Logs always go to stdout, as text in debug builds and as JSON
/// in release builds. They are also sent to Loki when its credentials are set.
pub(crate) fn init() -> Result<Option<Loki>> {
    let filter = EnvFilter::builder()
        .with_default_directive(LevelFilter::INFO.into())
        .from_env_lossy();

    let stdout = if cfg!(debug_assertions) {
        tracing_subscriber::fmt::layer().boxed()
    } else {
        tracing_subscriber::fmt::layer()
            .json()
            .flatten_event(true)
            .boxed()
    };

    let get = |name| std::env::var(name).ok().filter(|value| !value.is_empty());

    let (loki_layer, transport) =
        match (get("LOKI_HOST"), get("LOKI_USERNAME"), get("LOKI_PASSWORD")) {
            (Some(host), Some(username), Some(password)) => {
                let (layer, controller, task) = loki(&host, &username, &password)?;
                (Some(layer), Some((controller, task)))
            }
            _ => (None, None),
        };

    tracing_subscriber::registry()
        .with(filter)
        .with(stdout)
        .with(loki_layer)
        .try_init()
        .context("could not install the log subscriber")?;

    let Some((controller, task)) = transport else {
        tracing::info!("missing loki credentials, skipping loki transport");
        return Ok(None);
    };

    let worker = tokio::spawn(task);
    tracing::info!("using loki transport");

    Ok(Some(Loki { controller, worker }))
}

fn loki(
    host: &str,
    username: &str,
    password: &str,
) -> Result<(
    tracing_loki::Layer,
    BackgroundTaskController,
    BackgroundTask,
)> {
    // The push path is joined onto this URL, which drops the last segment without a trailing slash.
    let url = Url::parse(&format!("{}/", host.trim_end_matches('/')))
        .context("LOKI_HOST is not a valid URL")?;
    let credentials = STANDARD.encode(format!("{username}:{password}"));

    Ok(tracing_loki::builder()
        .label("service_name", "lichess-puzzles-api")?
        .http_header("Authorization", format!("Basic {credentials}"))?
        .http_header("X-Scope-OrgID", "max")?
        .build_controller_url(url)?)
}
