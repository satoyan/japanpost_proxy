use axum::{
    routing::{get, post},
    Router,
};
use std::env;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::sync::Mutex;

use crate::api_client::{get_token, AppError};
use crate::handlers::{search_address, search_zip_by_address, AppState};

pub async fn create_app() -> Result<Router, AppError> {
    dotenvy::dotenv().ok();

    let initial_token = match get_token().await {
        Ok(token) => token,
        Err(e) => {
            eprintln!("Error during application startup: {:?}", e);
            eprintln!("This is likely because the CLIENT_ID and SECRET_KEY in the .env file are incorrect or missing.");
            eprintln!("Please verify your credentials and try again.");
            return Err(e);
        }
    };

    let state = AppState {
        token_info: Arc::new(Mutex::new(initial_token)),
    };

    let app = Router::new()
        .route("/search/:postal_code", get(search_address))
        .route("/addresszip", post(search_zip_by_address))
        .with_state(state);

    Ok(app)
}

pub async fn run_app(app: Router) {
    let port = env::var("APP_PORT")
        .unwrap_or_else(|_| "3000".to_string())
        .parse::<u16>()
        .expect("APP_PORT must be a valid port number");

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    println!("listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app.into_make_service())
        .await
        .unwrap();
}
