use crate::errors::AppError;
use crate::modules::keypair::model::KeyPair;
use crate::modules::keypair::repository::KeyPairRepository;
use sqlx::PgExecutor;
use uuid::Uuid;

#[derive(Clone)]
pub struct KeyPairService {
  repository: KeyPairRepository,
}

impl KeyPairService {
  pub fn new(repository: KeyPairRepository) -> Self {
    Self { repository }
  }

  pub async fn create_keypair(
    &self,
    executor: impl PgExecutor<'_>,
    public_key: String,
    private_key: String,
    user_id: Uuid,
  ) -> Result<(), AppError> {
    self
      .repository
      .create(executor, Uuid::new_v4(), &public_key, &private_key, user_id)
      .await
      .map_err(AppError::from)
  }

  pub async fn find_keypair_by_id(&self, id: String) -> Result<KeyPair, AppError> {
    self
      .repository
      .find_keypair_by_id(id)
      .await
      .map_err(|error| {
        if matches!(error, sqlx::Error::RowNotFound) {
          AppError::NotFound
        } else {
          AppError::from(error)
        }
      })
  }

  pub async fn find_keypair_by_user_id(&self, user_id: String) -> Result<KeyPair, AppError> {
    self
      .repository
      .find_keypair_by_user_id(user_id)
      .await
      .map_err(|error| {
        if matches!(error, sqlx::Error::RowNotFound) {
          AppError::NotFound
        } else {
          AppError::from(error)
        }
      })
  }
}
