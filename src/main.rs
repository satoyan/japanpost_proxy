mod api_client;
mod app;
mod handlers;
mod models;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    let app = match app::create_app().await {
        Ok(app) => app,
        Err(e) => {
            eprintln!("Failed to create app: {:?}", e);
            std::process::exit(1);
        }
    };

    app::run_app(app).await;
}