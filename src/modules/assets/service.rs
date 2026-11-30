use thiserror::Error;

use super::{
  dto::{CreateAssetRequest, UpdateAssetRequest},
  model::Asset,
  repository::AssetRepository,
};

#[derive(Debug, Error)]
pub enum AssetError {
  #[error("{0}")]
  Validation(String),

  #[error("Asset not found")]
  NotFound,

  #[error("Database error: {0}")]
  Database(#[from] sqlx::Error),
}

#[derive(Clone)]
pub struct AssetService {
  repository: AssetRepository,
}

impl AssetService {
  pub fn new(repository: AssetRepository) -> Self {
    Self { repository }
  }

  pub async fn create(&self, payload: CreateAssetRequest) -> Result<Asset, AssetError> {
    payload.validate().map_err(AssetError::Validation)?;

    Ok(self.repository.create(&payload).await?)
  }

  pub async fn find_by_id(&self, id: i16) -> Result<Asset, AssetError> {
    self
      .repository
      .find_by_id(id)
      .await?
      .ok_or(AssetError::NotFound)
  }

  pub async fn find_all(&self) -> Result<Vec<Asset>, AssetError> {
    Ok(self.repository.find_all().await?)
  }

  pub async fn update(&self, id: i16, payload: UpdateAssetRequest) -> Result<Asset, AssetError> {
    payload.validate().map_err(AssetError::Validation)?;

    self
      .repository
      .update(id, &payload)
      .await?
      .ok_or(AssetError::NotFound)
  }

  pub async fn delete(&self, id: i16) -> Result<(), AssetError> {
    let deleted = self.repository.delete(id).await?;

    if !deleted {
      return Err(AssetError::NotFound);
    }

    Ok(())
  }
}
