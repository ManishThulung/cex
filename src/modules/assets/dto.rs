use serde::Deserialize;

use super::model::AssetType;

#[derive(Debug, Deserialize)]
pub struct CreateAssetRequest {
  pub symbol: String,
  pub name: String,
  pub asset_type: AssetType,
  pub chain: Option<String>,
  pub contract_address: Option<String>,
  pub decimals: i16,
}

#[derive(Debug, Deserialize)]
pub struct UpdateAssetRequest {
  pub symbol: String,
  pub name: String,
  pub asset_type: AssetType,
  pub chain: Option<String>,
  pub contract_address: Option<String>,
  pub decimals: i16,
  pub is_active: bool,
}

impl CreateAssetRequest {
  pub fn validate(&self) -> Result<(), String> {
    validate_asset_fields(
      &self.symbol,
      &self.name,
      &self.asset_type,
      &self.chain,
      &self.contract_address,
      self.decimals,
    )
  }
}

impl UpdateAssetRequest {
  pub fn validate(&self) -> Result<(), String> {
    validate_asset_fields(
      &self.symbol,
      &self.name,
      &self.asset_type,
      &self.chain,
      &self.contract_address,
      self.decimals,
    )
  }
}

fn validate_asset_fields(
  symbol: &str,
  name: &str,
  asset_type: &AssetType,
  chain: &Option<String>,
  contract_address: &Option<String>,
  decimals: i16,
) -> Result<(), String> {
  if symbol.trim().is_empty() {
    return Err("Symbol is required".into());
  }

  if name.trim().is_empty() {
    return Err("Name is required".into());
  }

  if !(0..=18).contains(&decimals) {
    return Err("Decimals must be between 0 and 18".into());
  }

  match asset_type {
    AssetType::Fiat => {
      if chain.is_some() || contract_address.is_some() {
        return Err("Fiat assets cannot have a chain or contract address".into());
      }
    }
    AssetType::Native => {
      if chain.as_deref().is_none_or(str::is_empty) {
        return Err("Native assets require a chain".into());
      }

      if contract_address.is_some() {
        return Err("Native assets cannot have a contract address".into());
      }
    }
    AssetType::Token => {
      if chain.as_deref().is_none_or(str::is_empty) {
        return Err("Token assets require a chain".into());
      }

      if contract_address.as_deref().is_none_or(str::is_empty) {
        return Err("Token assets require a contract address".into());
      }
    }
  }

  Ok(())
}
