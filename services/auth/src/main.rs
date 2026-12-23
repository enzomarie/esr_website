// Authentification de l'administration : à écrire quand la méthode sera choisie.

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    commun::init_logs();
    commun::demarrer(axum::Router::new()).await
}
