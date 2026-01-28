use std::net::SocketAddr;
use tokio::signal;
use tokio_util::sync::CancellationToken;
use tonic::transport::Server;
use tracing::{error, info};

mod application;
mod bootstrap;
mod data;
mod domain;
mod infrastructure;
mod presentation;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    infrastructure::logging::init();
    info!("starting server...");

    let cfg = infrastructure::config::AppConfig::from_env()?;
    let (http_router, grpc_service) = bootstrap::create_app(&cfg).await?;

    let listener =
        tokio::net::TcpListener::bind(format!("{}:{}", cfg.http_host, cfg.http_port)).await?;
    let grpc_addr: SocketAddr = format!("{}:{}", cfg.grpc_host, cfg.grpc_port).parse()?;

    let shutdown = CancellationToken::new();
    let shutdown_signals = shutdown.clone();
    tokio::spawn(async move {
        graceful_shutdown().await;
        shutdown_signals.cancel();
    });

    let shutdown_http = shutdown.clone();
    let http_handle = tokio::spawn(async move {
        info!("HTTP listening on {}", listener.local_addr()?);
        axum::serve(listener, http_router.into_make_service())
            .with_graceful_shutdown(shutdown_http.cancelled_owned())
            .await
    });

    let shutdown_grpc = shutdown.clone();
    let grpc_handle = tokio::spawn(async move {
        info!("gRPC listening on {}", grpc_addr);
        Server::builder()
            .add_service(grpc_service)
            .serve_with_shutdown(grpc_addr, shutdown_grpc.cancelled_owned())
            .await
    });

    tokio::select! {
        res = http_handle => {
            if let Err(err) = res {
                error!("HTTP server error: {}", err);
                shutdown.cancel();
            }
        }
        res = grpc_handle => {
            if let Err(err) = res {
                error!("GRPC server error: {}", err);
                shutdown.cancel();
            }
        }
    }

    Ok(())
}

async fn graceful_shutdown() {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {info!("received SIGINT, shutting down");},
        _ = terminate => {info!("received SIGTERM, shutting down");},
    }
}
