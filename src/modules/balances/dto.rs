use rust_decimal::Decimal;
use serde::Deserialize;
use validator::Validate;

#[derive(Debug, Deserialize, Validate)]
pub struct CreditBalanceRequest {
  pub asset_id: i16,

  #[validate(custom(function = "validate_positive_amount"))]
  pub amount: Decimal,
}

fn validate_positive_amount(amount: &Decimal) -> Result<(), validator::ValidationError> {
  if *amount <= Decimal::ZERO {
    return Err(validator::ValidationError::new("amount_must_be_positive"));
  }

  Ok(())
}

#[derive(Debug, Deserialize)]
pub struct BalanceParams {
  pub asset_id: i16,
}
