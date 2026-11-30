use sqlx::PgPool;

use super::{
  dto::{CreateAssetRequest, UpdateAssetRequest},
  model::{Asset, AssetRow},
};

#[derive(Clone)]
pub struct AssetRepository {
  db: PgPool,
}

impl AssetRepository {
  pub fn new(db: PgPool) -> Self {
    Self { db }
  }

  pub async fn create(&self, payload: &CreateAssetRequest) -> Result<Asset, sqlx::Error> {
    let row = sqlx::query_as::<_, AssetRow>(
      r#"
            INSERT INTO assets (
                symbol,
                name,
                asset_type,
                chain,
                contract_address,
                decimals
            )
            VALUES ($1, $2, $3, $4, $5, $6)
            RETURNING *
            "#,
    )
    .bind(payload.symbol.trim())
    .bind(payload.name.trim())
    .bind(payload.asset_type.as_str())
    .bind(&payload.chain)
    .bind(&payload.contract_address)
    .bind(payload.decimals)
    .fetch_one(&self.db)
    .await?;

    Asset::try_from(row).map_err(|_| sqlx::Error::RowNotFound)
  }

  pub async fn find_by_id(&self, id: i16) -> Result<Option<Asset>, sqlx::Error> {
    let row = sqlx::query_as::<_, AssetRow>("SELECT * FROM assets WHERE id = $1")
      .bind(id)
      .fetch_optional(&self.db)
      .await?;

    row
      .map(Asset::try_from)
      .transpose()
      .map_err(|_| sqlx::Error::RowNotFound)
  }

  pub async fn find_all(&self) -> Result<Vec<Asset>, sqlx::Error> {
    let rows = sqlx::query_as::<_, AssetRow>("SELECT * FROM assets ORDER BY id ASC")
      .fetch_all(&self.db)
      .await?;

    rows
      .into_iter()
      .map(|row| Asset::try_from(row).map_err(|_| sqlx::Error::RowNotFound))
      .collect()
  }

  pub async fn update(
    &self,
    id: i16,
    payload: &UpdateAssetRequest,
  ) -> Result<Option<Asset>, sqlx::Error> {
    let row = sqlx::query_as::<_, AssetRow>(
      r#"
            UPDATE assets
            SET
                symbol = $2,
                name = $3,
                asset_type = $4,
                chain = $5,
                contract_address = $6,
                decimals = $7,
                is_active = $8
            WHERE id = $1
            RETURNING *
            "#,
    )
    .bind(id)
    .bind(payload.symbol.trim())
    .bind(payload.name.trim())
    .bind(payload.asset_type.as_str())
    .bind(&payload.chain)
    .bind(&payload.contract_address)
    .bind(payload.decimals)
    .bind(payload.is_active)
    .fetch_optional(&self.db)
    .await?;

    row
      .map(Asset::try_from)
      .transpose()
      .map_err(|_| sqlx::Error::RowNotFound)
  }

  pub async fn delete(&self, id: i16) -> Result<bool, sqlx::Error> {
    let result = sqlx::query("DELETE FROM assets WHERE id = $1")
      .bind(id)
      .execute(&self.db)
      .await?;

    Ok(result.rows_affected() > 0)
  }
}
