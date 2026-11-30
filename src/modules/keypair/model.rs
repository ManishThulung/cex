use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Serialize, FromRow)]
pub struct KeyPair {
  pub id: Uuid,
  pub public_key: String,
  pub private_key: String,
  pub user_id: String,
  pub created_at: DateTime<Utc>,
}
