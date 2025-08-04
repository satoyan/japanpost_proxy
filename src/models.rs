use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
pub struct TokenInfo {
    pub token: String,
    pub expires_at: DateTime<Utc>,
}



#[derive(Debug, Deserialize, Serialize)]
pub struct JTokenRes {
    pub token: String,
    pub token_type: String,
    pub expires_in: i32,
    pub scope: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct AddressReq {
    #[serde(rename = "pref_code")]
    pub pref_code: Option<String>,
    #[serde(rename = "pref_name")]
    pub pref_name: Option<String>,
    #[serde(rename = "pref_kana")]
    pub pref_kana: Option<String>,
    #[serde(rename = "pref_roma")]
    pub pref_roma: Option<String>,
    #[serde(rename = "city_code")]
    pub city_code: Option<String>,
    #[serde(rename = "city_name")]
    pub city_name: Option<String>,
    #[serde(rename = "city_kana")]
    pub city_kana: Option<String>,
    #[serde(rename = "city_roma")]
    pub city_roma: Option<String>,
    #[serde(rename = "town_name")]
    pub town_name: Option<String>,
    #[serde(rename = "town_kana")]
    pub town_kana: Option<String>,
    #[serde(rename = "town_roma")]
    pub town_roma: Option<String>,
    #[serde(rename = "freeword")]
    pub freeword: Option<String>,
    #[serde(rename = "flg_getcity")]
    pub flg_getcity: Option<f64>,
    #[serde(rename = "flg_getpref")]
    pub flg_getpref: Option<f64>,
    pub page: Option<i32>,
    pub limit: Option<i32>,
}


