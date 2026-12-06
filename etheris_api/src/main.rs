use std::sync::Arc;

use etheris_api::{build_router, config::ApiConfig, state::AppState};
use etheris_database::EtherisDatabase;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let _ = dotenv::dotenv();

    let config = Arc::new(ApiConfig::from_env()?);

    let env_filter = tracing_subscriber::EnvFilter::try_new(&config.rust_log)
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));
    tracing_subscriber::fmt().with_env_filter(env_filter).init();

    if config.using_fallback_dev_secret {
        tracing::warn!(
            "Using fallback dev API_SESSION_SECRET because API_DEV_LOGIN_ENABLED=true; configure API_SESSION_SECRET in production"
        );
    }

    tracing::info!(
        bind_addr = %config.bind_addr,
        database = %config.database_name,
        oauth_configured = config.oauth_configured(),
        dev_login_enabled = config.dev_login_enabled,
        "Starting Etheris Next Web API"
    );

    let db = Arc::new(EtherisDatabase::connect(&config.database_uri, &config.database_name).await?);
    db.setup().await?;

    let app = build_router(AppState::new(db, config.clone()));
    let listener = tokio::net::TcpListener::bind(&config.bind_addr).await?;
    tracing::info!(addr = %config.bind_addr, "HTTP server listening");

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    tracing::info!("Etheris Next Web API shut down cleanly");
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        if let Err(err) = tokio::signal::ctrl_c().await {
            tracing::error!(error = %err, "Failed to install Ctrl+C signal handler");
        }
    };

    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut signal) => {
                signal.recv().await;
            }
            Err(err) => {
                tracing::error!(error = %err, "Failed to install SIGTERM handler");
                std::future::pending::<()>().await;
            }
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {
            tracing::info!("Received Ctrl+C signal");
        }
        _ = terminate => {
            tracing::info!("Received SIGTERM signal");
        }
    }
}
