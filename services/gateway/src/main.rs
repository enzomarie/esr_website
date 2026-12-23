// Point d'entrée unique : transmet les requêtes publiques aux services.
// Seules les routes déclarées ici sont accessibles de l'extérieur.
use axum::{
    Router, extract::State, http::StatusCode, http::header, response::IntoResponse, routing::get,
};

#[derive(Clone)]
struct Etat {
    client: reqwest::Client,
    catalogue: String,
}

async fn produits(State(etat): State<Etat>) -> Result<impl IntoResponse, StatusCode> {
    let corps = async {
        etat.client
            .get(format!("{}/produits", etat.catalogue))
            .send()
            .await?
            .error_for_status()?
            .text()
            .await
    }
    .await
    .map_err(|erreur| {
        tracing::error!(%erreur, "service catalogue injoignable");
        StatusCode::BAD_GATEWAY
    })?;
    Ok(([(header::CONTENT_TYPE, "application/json")], corps))
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    commun::init_logs();
    let etat = Etat {
        client: reqwest::Client::new(),
        catalogue: std::env::var("CATALOGUE_URL")
            .unwrap_or_else(|_| "http://catalogue:3000".into()),
    };
    let routes = Router::new()
        .route("/api/produits", get(produits))
        .with_state(etat);
    commun::demarrer(routes).await
}
