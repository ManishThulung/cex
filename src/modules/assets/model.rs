use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum AssetType {
  Fiat,
  Native,
  Token,
}

impl AssetType {
  pub fn as_str(&self) -> &'static str {
    match self {
      Self::Fiat => "fiat",
      Self::Native => "native",
      Self::Token => "token",
    }
  }
}

impl TryFrom<String> for AssetType {
  type Error = String;

  fn try_from(value: String) -> Result<Self, Self::Error> {
    match value.as_str() {
      "fiat" => Ok(Self::Fiat),
      "native" => Ok(Self::Native),
      "token" => Ok(Self::Token),
      _ => Err(format!("Invalid asset type: {value}")),
    }
  }
}

#[derive(Debug, Clone, Serialize)]
pub struct Asset {
  pub id: i16,
  pub symbol: String,
  pub name: String,
  pub asset_type: AssetType,
  pub chain: Option<String>,
  pub contract_address: Option<String>,
  pub decimals: i16,
  pub is_active: bool,
  pub created_at: DateTime<Utc>,
}

// Internal representation matching the PostgreSQL row.
#[derive(Debug, FromRow)]
pub struct AssetRow {
  pub id: i16,
  pub symbol: String,
  pub name: String,
  pub asset_type: String,
  pub chain: Option<String>,
  pub contract_address: Option<String>,
  pub decimals: i16,
  pub is_active: bool,
  pub created_at: DateTime<Utc>,
}

impl TryFrom<AssetRow> for Asset {
  type Error = String;

  fn try_from(row: AssetRow) -> Result<Self, Self::Error> {
    Ok(Self {
      id: row.id,
      symbol: row.symbol,
      name: row.name,
      asset_type: AssetType::try_from(row.asset_type)?,
      chain: row.chain,
      contract_address: row.contract_address,
      decimals: row.decimals,
      is_active: row.is_active,
      created_at: row.created_at,
    })
  }
}
