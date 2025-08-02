use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Json},
    routing::{get, post},
    Router,
};
use chrono::{DateTime, Utc};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::sync::Mutex;

#[derive(Clone)]
struct AppState {
    token_info: Arc<Mutex<TokenInfo>>,
}

#[derive(Clone, Serialize, Deserialize)]
struct TokenInfo {
    token: String,
    expires_at: DateTime<Utc>,
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    let initial_token = match get_token().await {
        Ok(token) => token,
        Err(e) => {
            eprintln!("Error during application startup: {:?}", e);
            eprintln!("This is likely because the CLIENT_ID and SECRET_KEY in the .env file are incorrect or missing.");
            eprintln!("Please verify your credentials and try again.");
            return;
        }
    };

    let state = AppState {
        token_info: Arc::new(Mutex::new(initial_token)),
    };

    let app = Router::new()
        .route("/search/:postal_code", get(search_address))
        .route("/addresszip", post(search_zip_by_address))
        .with_state(state);

    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    println!("listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app.into_make_service())
        .await
        .unwrap();
}

async fn get_token() -> Result<TokenInfo, AppError> {
    let client_id = std::env::var("CLIENT_ID").expect("CLIENT_ID must be set");
    let secret_key = std::env::var("SECRET_KEY").expect("SECRET_KEY must be set");
    let source_ip = std::env::var("SOURCE_IP").expect("SOURCE_IP must be set");

    let client = Client::new();
    let response = client
        .post("https://api.da.pf.japanpost.jp/api/v1/j/token")
        .header("x-forwarded-for", source_ip)
        .header(reqwest::header::USER_AGENT, "curl/7.81.0") // Mimic curl's user agent
        .json(&serde_json::json!({
            "grant_type": "client_credentials",
            "client_id": client_id,
            "secret_key": secret_key
        }))
        .send()
        .await?;

    if response.status().is_success() {
        let token_res: JTokenRes = response.json().await?;
        let expires_in = chrono::Duration::seconds(token_res.expires_in.into());
        let token_info = TokenInfo {
            token: token_res.token,
            expires_at: Utc::now() + expires_in,
        };
        Ok(token_info)
    } else {
        let status = response.status();
        let text = response
            .text()
            .await
            .unwrap_or_else(|_| "Could not read error body".to_string());
        Err(AppError::TokenRequestFailed { status, text })
    }
}

async fn search_address(
    State(state): State<AppState>,
    Path(postal_code): Path<String>,
) -> Result<Json<SearchcodeSearchRes>, AppError> {
    let mut token_info = state.token_info.lock().await;

    if Utc::now() >= token_info.expires_at {
        *token_info = get_token().await?;
    }

    let client = Client::new();
    let response = client
        .get(&format!(
            "https://api.da.pf.japanpost.jp/api/v1/searchcode/{}",
            postal_code
        ))
        .bearer_auth(&token_info.token)
        .header(reqwest::header::USER_AGENT, "curl/7.81.0") // Mimic curl's user agent
        .send()
        .await?;

    if response.status().is_success() {
        let search_res: SearchcodeSearchRes = response.json().await?;
        Ok(Json(search_res))
    } else {
        Err(AppError::ApiError(response.status()))
    }
}

async fn search_zip_by_address(
    State(state): State<AppState>,
    Json(payload): Json<AddressReq>,
) -> Result<Json<AddressRes>, AppError> {
    let mut token_info = state.token_info.lock().await;

    if Utc::now() >= token_info.expires_at {
        *token_info = get_token().await?;
    }

    let client = Client::new();
    let response = client
        .post("https://api.da.pf.japanpost.jp/api/v1/addresszip")
        .bearer_auth(&token_info.token)
        .header(reqwest::header::USER_AGENT, "curl/7.81.0") // Mimic curl's user agent
        .json(&payload)
        .send()
        .await?;

    if response.status().is_success() {
        let address_res: AddressRes = response.json().await?;
        Ok(Json(address_res))
    } else {
        Err(AppError::ApiError(response.status()))
    }
}

#[derive(Debug, Deserialize, Serialize)]
struct SearchcodeSearchRes {
    page: i32,
    limit: i32,
    count: i32,
    searchtype: String,
    addresses: Vec<Address>,
}

#[derive(Debug, Deserialize, Serialize)]
struct Address {
    dgacode: Option<String>,
    zip_code: Option<String>,
    pref_code: Option<String>,
    pref_name: Option<String>,
    pref_kana: Option<String>,
    pref_roma: Option<String>,
    city_code: Option<String>,
    city_name: Option<String>,
    city_kana: Option<String>,
    city_roma: Option<String>,
    town_name: Option<String>,
    town_kana: Option<String>,
    town_roma: Option<String>,
    biz_name: Option<String>,
    biz_kana: Option<String>,
    biz_roma: Option<String>,
    block_name: Option<String>,
    other_name: Option<String>,
    address: Option<String>,
    longitude: Option<String>,
    latitude: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
struct JTokenRes {
    token: String,
    token_type: String,
    expires_in: i32,
    scope: String,
}

#[derive(Debug, Deserialize, Serialize)]
struct AddressReq {
    #[serde(rename = "pref_code")]
    pref_code: Option<String>,
    #[serde(rename = "pref_name")]
    pref_name: Option<String>,
    #[serde(rename = "pref_kana")]
    pref_kana: Option<String>,
    #[serde(rename = "pref_roma")]
    pref_roma: Option<String>,
    #[serde(rename = "city_code")]
    city_code: Option<String>,
    #[serde(rename = "city_name")]
    city_name: Option<String>,
    #[serde(rename = "city_kana")]
    city_kana: Option<String>,
    #[serde(rename = "city_roma")]
    city_roma: Option<String>,
    #[serde(rename = "town_name")]
    town_name: Option<String>,
    #[serde(rename = "town_kana")]
    town_kana: Option<String>,
    #[serde(rename = "town_roma")]
    town_roma: Option<String>,
    #[serde(rename = "freeword")]
    freeword: Option<String>,
    #[serde(rename = "flg_getcity")]
    flg_getcity: Option<f64>,
    #[serde(rename = "flg_getpref")]
    flg_getpref: Option<f64>,
    page: Option<i32>,
    limit: Option<i32>,
}

#[derive(Debug, Deserialize, Serialize)]
struct AddressRes {
    level: i32,
    page: i32,
    limit: i32,
    count: i32,
    addresses: Vec<AddressDetail>,
}

#[derive(Debug, Deserialize, Serialize)]
struct AddressDetail {
    #[serde(rename = "zip_code")]
    zip_code: Option<String>,
    #[serde(rename = "pref_code")]
    pref_code: Option<String>,
    #[serde(rename = "pref_name")]
    pref_name: Option<String>,
    #[serde(rename = "pref_kana")]
    pref_kana: Option<String>,
    #[serde(rename = "pref_roma")]
    pref_roma: Option<String>,
    #[serde(rename = "city_code")]
    city_code: Option<String>,
    #[serde(rename = "city_name")]
    city_name: Option<String>,
    #[serde(rename = "city_kana")]
    city_kana: Option<String>,
    #[serde(rename = "city_roma")]
    city_roma: Option<String>,
    #[serde(rename = "town_name")]
    town_name: Option<String>,
    #[serde(rename = "town_kana")]
    town_kana: Option<String>,
    #[serde(rename = "town_roma")]
    town_roma: Option<String>,
}

#[derive(Debug)]
enum AppError {
    Reqwest(reqwest::Error),
    TokenRequestFailed { status: StatusCode, text: String },
    ApiError(StatusCode),
}

// Implement IntoResponse for AppError to convert it into an HTTP response
impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let (status, error_message) = match self {
            AppError::Reqwest(err) => (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()),
            AppError::TokenRequestFailed { status, text } => (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!(
                    "Failed to get token. Upstream API returned status {} with body: {}",
                    status, text
                ),
            ),
            AppError::ApiError(status) => (status, "API Error".to_string()),
        };

        (status, error_message).into_response()
    }
}

impl From<reqwest::Error> for AppError {
    fn from(err: reqwest::Error) -> Self {
        AppError::Reqwest(err)
    }
}