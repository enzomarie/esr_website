// À écrire : enregistrer une commande, les lister, les exporter en Excel.

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    commun::init_logs();
    let bdd = commun::connecter_bdd().await?;
    sqlx::migrate!().run(&bdd).await?;

    commun::demarrer(axum::Router::new()).await
}
