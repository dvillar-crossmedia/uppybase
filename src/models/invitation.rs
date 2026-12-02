use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use sha2::{Digest, Sha256};

use crate::models::Role;

/// An open offer to join. The link carries a token of which only the hash is stored.
#[model]
pub struct Invitation {
    pub id: Uuid,
    pub email: String,
    pub role: Role,
    #[serde(skip)]
    pub token_hash: String,
    pub expires_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Invitation {
    pub fn hash(token: &str) -> String {
        hex::encode(Sha256::digest(token.as_bytes()))
    }

    pub async fn open(token: &str) -> laravel::Result<Option<Self>> {
        let invitation = Self::first_where(Self::token_hash.eq(Self::hash(token))).await?;

        Ok(invitation.filter(|invitation| invitation.expires_at > laravel::now().timestamp()))
    }
}
