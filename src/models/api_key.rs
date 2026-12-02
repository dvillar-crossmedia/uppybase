use laravel::model::{BelongsTo, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;
use sha2::{Digest, Sha256};

use crate::models::User;

/// A bearer token for the REST API. Only its hash is stored; the token itself is shown once, on creation.
#[model]
pub struct ApiKey {
    pub id: Uuid,
    pub user_id: Uuid,
    pub name: String,
    #[serde(skip)]
    pub token_hash: String,
    /// The start of the token, kept so a key can be recognized in a list.
    pub token_prefix: String,
    pub last_used_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl ApiKey {
    pub fn generate_token() -> String {
        format!("uppy_{}", laravel::str::random(40))
    }

    pub fn hash(token: &str) -> String {
        hex::encode(Sha256::digest(token.as_bytes()))
    }

    pub fn prefix(token: &str) -> String {
        token.chars().take(10).collect()
    }
}
