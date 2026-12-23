//! Code partagé par tous les services.

use axum::{Router, routing::get};
use sqlx::{PgPool, postgres::PgPoolOptions};
use tower_http::trace::TraceLayer;
use tracing_subscriber::EnvFilter;

/// Active les logs (niveau réglable avec la variable RUST_LOG).
pub fn init_logs() {
    let filtre = EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into());
    tracing_subscriber::fmt().with_env_filter(filtre).init();
}

/// Ouvre la connexion à PostgreSQL à partir de DATABASE_URL.
pub async fn connecter_bdd() -> anyhow::Result<PgPool> {
    let url = std::env::var("DATABASE_URL")?;
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&url)
        .await?;
    Ok(pool)
}

/// Ajoute la route /health et démarre le serveur sur le port 3000.
pub async fn demarrer(routes: Router) -> anyhow::Result<()> {
    let app = routes
        .route("/health", get(|| async { "ok" }))
        .layer(TraceLayer::new_for_http());
    let port = std::env::var("PORT").unwrap_or_else(|_| "3000".into());
    let ecoute = tokio::net::TcpListener::bind(format!("0.0.0.0:{port}")).await?;
    tracing::info!("serveur démarré sur le port {port}");
    axum::serve(ecoute, app)
        .with_graceful_shutdown(arret())
        .await?;
    Ok(())
}

/// Attend Ctrl+C ou le signal d'arrêt envoyé par Docker.
async fn arret() {
    use tokio::signal::unix::{SignalKind, signal};
    let mut sigterm = signal(SignalKind::terminate()).expect("signal SIGTERM");
    tokio::select! {
        _ = tokio::signal::ctrl_c() => {}
        _ = sigterm.recv() => {}
    }
}
