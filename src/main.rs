mod book;
mod bot;
mod commands;
mod config;
mod consts;
mod db;
mod errors;
mod events;
mod github;
mod helpers;
mod meme;
mod projects;
mod router;
mod state;
mod utils;
mod wallet;
mod welcome;

use std::{net::Ipv4Addr, sync::Arc};

use anyhow::Context;
use config::Config;
use cripto_api::coin_gecko::CoinGeckoService;
use octorust::{Client as GithubClient, auth::Credentials};
use projects::repository::ProjectRepository;
use router::setup::{RouterSecrets, RouterState};
use state::SharedState;
use tokio::net::TcpListener;
use tracing::info;
use tracing_subscriber::EnvFilter;
use wallet::services::WalletService;

impl serenity::prelude::TypeMapKey for SharedState {
    type Value = SharedState;
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // En producción las variables las inyecta Dokploy, el `.env` es solo para desarrollo.
    match dotenvy::dotenv() {
        Err(err) if !err.not_found() => return Err(err).context("invalid .env file"),
        _ => {}
    }

    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let config = Config::from_env()?;

    let pool = db::get_pool(&config.database_url)
        .await
        .context("cannot connect to the database")?;

    let github_client = GithubClient::new(
        String::from("chad-discord-bot"),
        Credentials::Token(config.github_token),
    )
    .context("cannot create the github client")?;

    let wallet_service = WalletService::new(Arc::new(pool.clone()));

    let mut discord_client = bot::setup(config.discord_token, config.discord_guild_id)
        .await
        .context("cannot create the discord client")?;

    {
        let mut data = discord_client.data.write().await;

        data.insert::<SharedState>(SharedState {
            project_repository: ProjectRepository::new(Arc::new(pool)),
            github_client,
            wallet_service: wallet_service.clone(),
            coin_service: CoinGeckoService::new(&config.coin_gecko_api_key),
        });
    }

    let router = router::setup::build_router(
        RouterSecrets {
            bot_api_key: config.bot_api_key,
        },
        RouterState(discord_client.http.clone(), wallet_service),
    );

    let listener = TcpListener::bind((Ipv4Addr::UNSPECIFIED, config.port))
        .await
        .with_context(|| format!("cannot bind port {}", config.port))?;

    info!("HTTP server listening on {}", listener.local_addr()?);

    let shard_manager = discord_client.shard_manager.clone();

    // Si el bot o el servidor http terminan, el proceso termina para que el contenedor se reinicie.
    tokio::select! {
        result = discord_client.start() => {
            result.context("discord client stopped")?;
            anyhow::bail!("discord client stopped unexpectedly");
        }
        result = axum::serve(listener, router) => {
            result.context("http server stopped")?;
            anyhow::bail!("http server stopped unexpectedly");
        }
        result = shutdown_signal() => {
            result.context("cannot listen for shutdown signals")?;
            info!("Shutdown signal received");
            shard_manager.shutdown_all().await;
        }
    }

    Ok(())
}

#[cfg(unix)]
async fn shutdown_signal() -> std::io::Result<()> {
    use tokio::signal::unix::{SignalKind, signal};

    // Docker detiene los contenedores con SIGTERM.
    let mut terminate = signal(SignalKind::terminate())?;

    tokio::select! {
        result = tokio::signal::ctrl_c() => result,
        _ = terminate.recv() => Ok(()),
    }
}

#[cfg(not(unix))]
async fn shutdown_signal() -> std::io::Result<()> {
    tokio::signal::ctrl_c().await
}
