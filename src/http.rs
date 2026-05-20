use gloo_net::http::{Request, Response};
use serde::{de::DeserializeOwned, Serialize};
use std::error::Error;

pub type HttpResult<T> = Result<T, Box<dyn Error>>;

/// Performs a GET request and deserializes the JSON response.
pub async fn get<T: DeserializeOwned>(url: &str) -> HttpResult<T> {
    let resp = Request::get(url).send().await?;
    if !resp.ok() {
        return Err(format!("HTTP request failed with status: {}", resp.status()).into());
    }
    let json = resp.json::<T>().await?;
    Ok(json)
}

/// Performs a POST request with a JSON body and deserializes the JSON response.
pub async fn post<T: Serialize, R: DeserializeOwned>(url: &str, body: &T) -> HttpResult<R> {
    let resp = Request::post(url)
        .json(body)
        .map_err(|e| e.to_string())?
        .send()
        .await?;
    
    if !resp.ok() {
        return Err(format!("HTTP request failed with status: {}", resp.status()).into());
    }
    let json = resp.json::<R>().await?;
    Ok(json)
}

/// Helper to check if a response is successful.
pub fn is_success(resp: &Response) -> bool {
    resp.ok()
}
