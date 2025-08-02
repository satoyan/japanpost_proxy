use axum::{
    extract::{Path, State},
    response::Json,
};
use std::sync::Arc;
use tokio::sync::Mutex;

use crate::api_client::{get_token, search_address_api, search_zip_by_address_api, AppError};
use crate::models::{AddressReq, AddressRes, SearchcodeSearchRes, TokenInfo};

#[derive(Clone)]
pub struct AppState {
    pub token_info: Arc<Mutex<TokenInfo>>,
}

pub async fn search_address(
    State(state): State<AppState>,
    Path(postal_code): Path<String>,
) -> Result<Json<SearchcodeSearchRes>, AppError> {
    let mut token_info = state.token_info.lock().await;

    if chrono::Utc::now() >= token_info.expires_at {
        *token_info = get_token().await?;
    }

    let search_res = search_address_api(&token_info.token, &postal_code).await?;
    Ok(Json(search_res))
}

pub async fn search_zip_by_address(
    State(state): State<AppState>,
    Json(payload): Json<AddressReq>,
) -> Result<Json<AddressRes>, AppError> {
    let mut token_info = state.token_info.lock().await;

    if chrono::Utc::now() >= token_info.expires_at {
        *token_info = get_token().await?;
    }

    let address_res = search_zip_by_address_api(&token_info.token, payload).await?;
    Ok(Json(address_res))
}
