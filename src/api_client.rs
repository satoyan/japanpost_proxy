use axum::http::StatusCode;
use axum::response::IntoResponse;
use chrono::Utc;
use reqwest::Client;
use std::env;

use crate::models::{AddressReq, JTokenRes, TokenInfo};
use serde_json::Value;

#[derive(Debug)]
pub enum AppError {
    Reqwest(reqwest::Error),
    TokenRequestFailed { status: StatusCode, text: String },
    ApiError(StatusCode, Value),
}



impl From<reqwest::Error> for AppError {
    fn from(err: reqwest::Error) -> Self {
        AppError::Reqwest(err)
    }
}

pub async fn get_token() -> Result<TokenInfo, AppError> {
    let client_id = env::var("CLIENT_ID").expect("CLIENT_ID must be set");
    let secret_key = env::var("SECRET_KEY").expect("SECRET_KEY must be set");
    let source_ip = env::var("SOURCE_IP").expect("SOURCE_IP must be set");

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

pub async fn search_address_api(
    token: &str,
    postal_code: &str,
) -> Result<Value, AppError> {
    let client = Client::new();
    let response = client
        .get(&format!(
            "https://api.da.pf.japanpost.jp/api/v1/searchcode/{}",
            postal_code
        ))
        .bearer_auth(token)
        .header(reqwest::header::USER_AGENT, "curl/7.81.0") // Mimic curl's user agent
        .send()
        .await?;

    if response.status().is_success() {
        let search_res: Value = response.json().await?;
        Ok(search_res)
    } else {
        let status = response.status();
        let text = response.json().await?;
        Err(AppError::ApiError(status, text))
    }
}

pub async fn search_zip_by_address_api(
    token: &str,
    payload: AddressReq,
) -> Result<Value, AppError> {
    let client = Client::new();
    let response = client
        .post("https://api.da.pf.japanpost.jp/api/v1/addresszip")
        .bearer_auth(token)
        .header(reqwest::header::USER_AGENT, "curl/7.81.0") // Mimic curl's user agent
        .json(&payload)
        .send()
        .await?;

    if response.status().is_success() {
        let address_res: Value = response.json().await?;
        Ok(address_res)
    } else {
        let status = response.status();
        let text = response.json().await?;
        Err(AppError::ApiError(status, text))
    }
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
            AppError::ApiError(status, value) => (status, value.to_string()),
        };

        (status, error_message).into_response()
    }
}