use laravel::prelude::*;
use serde_json::{Value, json};

const DOCUMENT: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/resources/openapi.json"));

/// The OpenAPI description of the REST API, pointed at this installation so its examples work as they are.
pub fn document() -> laravel::Result<Value> {
    let mut document: Value = serde_json::from_str(DOCUMENT)?;
    document["servers"] = json!([{ "url": laravel::config().app.url.trim_end_matches('/') }]);

    Ok(document)
}

pub async fn show() -> laravel::Result<Json<Value>> {
    Ok(Json(document()?))
}
