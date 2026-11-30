use rust_decimal::Decimal;
use uuid::Uuid;

use super::{model::Balance, repository::BalanceRepository};

#[derive(Debug, thiserror::Error)]
pub enum BalanceError {
  #[error("Invalid balance amount")]
  InvalidAmount,

  #[error("Asset not found or inactive")]
  AssetNotFound,

  #[error("Balance not found")]
  NotFound,

  #[error(transparent)]
  Database(#[from] sqlx::Error),
}

#[derive(Clone)]
pub struct BalanceService {
  repository: BalanceRepository,
}

impl BalanceService {
  pub fn new(repository: BalanceRepository) -> Self {
    Self { repository }
  }

  pub async fn get_user_balances(&self, user_id: Uuid) -> Result<Vec<Balance>, BalanceError> {
    Ok(self.repository.find_all_by_user(user_id).await?)
  }

  pub async fn get_balance(&self, user_id: Uuid, asset_id: i16) -> Result<Balance, BalanceError> {
    self
      .repository
      .find_by_user_and_asset(user_id, asset_id)
      .await?
      .ok_or(BalanceError::NotFound)
  }

  pub async fn create_balance(
    &self,
    user_id: Uuid,
    asset_id: i16,
  ) -> Result<Balance, BalanceError> {
    self
      .repository
      .create_if_not_exists(user_id, asset_id)
      .await
      .map_err(|error| {
        if matches!(&error, sqlx::Error::RowNotFound) {
          BalanceError::AssetNotFound
        } else {
          BalanceError::Database(error)
        }
      })
  }

  /// Internal operation for verified deposits or authorized credits.
  pub async fn credit_balance(
    &self,
    user_id: Uuid,
    asset_id: i16,
    amount: Decimal,
  ) -> Result<Balance, BalanceError> {
    if amount <= Decimal::ZERO {
      return Err(BalanceError::InvalidAmount);
    }

    self
      .repository
      .credit(user_id, asset_id, amount)
      .await?
      .ok_or(BalanceError::AssetNotFound)
  }
}
