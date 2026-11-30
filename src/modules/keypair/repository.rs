use crate::modules::keypair::model::KeyPair;
use sqlx::{PgExecutor, PgPool};
use uuid::Uuid;

#[derive(Clone)]
pub struct KeyPairRepository {
  pool: PgPool,
}

impl KeyPairRepository {
  pub fn new(pool: PgPool) -> Self {
    Self { pool }
  }

  pub async fn create_user(
    &self,
    executor: impl PgExecutor<'_>,
    id: Uuid,
    name: String,
    email: String,
    password_hash: String,
  ) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO users (id, name, email, password_hash) VALUES ($1, $2, $3, $4)")
      .bind(id)
      .bind(name)
      .bind(email)
      .bind(password_hash)
      .execute(executor)
      .await?;
    Ok(())
  }

  pub async fn create(
    &self,
    executor: impl PgExecutor<'_>,
    id: Uuid,
    public_key: &str,
    private_key: &str,
    user_id: Uuid,
  ) -> Result<(), sqlx::Error> {
    sqlx::query(
      "INSERT INTO key_pairs (id, public_key, private_key, user_id)
            VALUES ($1, $2, $3, $4)",
    )
    .bind(id)
    .bind(public_key)
    .bind(private_key)
    .bind(user_id)
    .execute(executor)
    .await?;
    Ok(())
  }

  pub async fn find_keypair_by_id(&self, id: String) -> Result<KeyPair, sqlx::Error> {
    sqlx::query_as::<_, KeyPair>(
      r#"
            SELECT id, public_key, private_key, created_at
            FROM key_pairs
            WHERE id = $1
            "#,
    )
    .bind(id)
    .fetch_one(&self.pool)
    .await
  }

  pub async fn find_keypair_by_user_id(&self, user_id: String) -> Result<KeyPair, sqlx::Error> {
    sqlx::query_as::<_, KeyPair>(
      r#"
            SELECT id, public_key, private_key, created_at
            FROM key_pairs
            WHERE user_id = $1
            "#,
    )
    .bind(user_id)
    .fetch_one(&self.pool)
    .await
  }

  // pub async fn update(&self, id: Uuid, name: &str, email: &str) -> Result<User, sqlx::Error> {
  //   sqlx::query_as::<_, User>(
  //     r#"
  //           UPDATE users
  //           SET name = $1,
  //               email = $2,
  //               updated_at = NOW()
  //           WHERE id = $3
  //           RETURNING id, name, email, created_at, updated_at
  //           "#,
  //   )
  //   .bind(name)
  //   .bind(email)
  //   .bind(id)
  //   .fetch_one(&self.pool)
  //   .await
  // }

  // pub async fn delete(&self, id: Uuid) -> Result<bool, sqlx::Error> {
  //   let result = sqlx::query("DELETE FROM users WHERE id = $1")
  //     .bind(id)
  //     .execute(&self.pool)
  //     .await?;

  //   Ok(result.rows_affected() > 0)
  // }
}
