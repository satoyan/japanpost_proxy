use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
pub struct TokenInfo {
    pub token: String,
    pub expires_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct SearchcodeSearchRes {
    pub page: i32,
    pub limit: i32,
    pub count: i32,
    pub searchtype: String,
    pub addresses: Vec<Address>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Address {
    pub dgacode: Option<String>,
    pub zip_code: Option<String>,
    pub pref_code: Option<String>,
    pub pref_name: Option<String>,
    pub pref_kana: Option<String>,
    pub pref_roma: Option<String>,
    pub city_code: Option<String>,
    pub city_name: Option<String>,
    pub city_kana: Option<String>,
    pub city_roma: Option<String>,
    pub town_name: Option<String>,
    pub town_kana: Option<String>,
    pub town_roma: Option<String>,
    pub biz_name: Option<String>,
    pub biz_kana: Option<String>,
    pub biz_roma: Option<String>,
    pub block_name: Option<String>,
    pub other_name: Option<String>,
    pub address: Option<String>,
    pub longitude: Option<String>,
    pub latitude: Option<String>,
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

#[derive(Debug, Deserialize, Serialize)]
pub struct AddressRes {
    pub level: i32,
    pub page: i32,
    pub limit: i32,
    pub count: i32,
    pub addresses: Vec<AddressDetail>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct AddressDetail {
    #[serde(rename = "zip_code")]
    pub zip_code: Option<String>,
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
}
