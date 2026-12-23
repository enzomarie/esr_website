use axum::{Json, Router, extract::State, http::StatusCode, routing::get};
use serde::Serialize;
use sqlx::PgPool;

#[derive(Serialize, sqlx::FromRow)]
struct Produit {
    id: i32,
    nom: String,
    prix_centimes: i32,
}

/// GET /produits : la liste des produits disponibles.
async fn liste_produits(State(bdd): State<PgPool>) -> Result<Json<Vec<Produit>>, StatusCode> {
    let produits = sqlx::query_as::<_, Produit>(
        "SELECT id, nom, prix_centimes FROM produits WHERE disponible ORDER BY nom",
    )
    .fetch_all(&bdd)
    .await
    .map_err(|erreur| {
        tracing::error!(%erreur, "lecture des produits impossible");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;
    Ok(Json(produits))
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    commun::init_logs();
    let bdd = commun::connecter_bdd().await?;
    sqlx::migrate!().run(&bdd).await?;

    let routes = Router::new()
        .route("/produits", get(liste_produits))
        .with_state(bdd);
    commun::demarrer(routes).await
}
