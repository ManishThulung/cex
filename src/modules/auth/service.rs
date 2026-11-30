use super::model::User;
use crate::errors::AppError;
use crate::modules::auth::repository::AuthRepository;
use crate::state::AppState;
use sqlx::PgExecutor;
use uuid::Uuid;

#[derive(Clone)]
pub struct AuthService {
  repository: AuthRepository,
}

impl AuthService {
  pub fn new(repository: AuthRepository) -> Self {
    Self { repository }
  }

  async fn create_user(
    &self,
    executor: impl PgExecutor<'_>,
    user_id: Uuid,
    name: String,
    email: String,
    password: String,
  ) -> Result<(), AppError> {
    let (name, email) = validate_user(&name, &email)?;

    self
      .repository
      .create(executor, user_id, name, email, password)
      .await
      .map_err(AppError::from)
  }

  pub async fn register_user(
    &self,
    state: &AppState,
    user_id: Uuid,
    name: String,
    email: String,
    hashed_password: String,
    public_key: String,
    encrypted_private_key: String,
  ) -> Result<(), AppError> {
    let mut tx = state.db.begin().await?;
    self
      .create_user(&mut *tx, user_id, name, email, hashed_password)
      .await?;
    state
      .keypair
      .create_keypair(&mut *tx, public_key, encrypted_private_key, user_id)
      .await?;
    tx.commit().await?;

    Ok(())
  }

  pub async fn find_user(&self, email: String) -> Result<User, AppError> {
    self.repository.find_user(email).await.map_err(|error| {
      if matches!(error, sqlx::Error::RowNotFound) {
        AppError::NotFound
      } else {
        AppError::from(error)
      }
    })
  }
}

fn validate_user(name: &str, email: &str) -> Result<(String, String), AppError> {
  let email = email.trim();

  if name.is_empty() || name.chars().count() > 100 {
    return Err(AppError::Validation(
      "Name must contain 1-100 characters".to_string(),
    ));
  }

  if email.is_empty()
    || email.len() > 255
    || !email.contains('@')
    || email.chars().any(char::is_whitespace)
  {
    return Err(AppError::Validation("Invalid email address".to_string()));
  }

  Ok((name.to_string(), email.to_string()))
}
