use crate::helpers::encryption::{encrypt_private_key, load_encryption_key};
use crate::helpers::hash::{hash_password, verify_password};
use crate::helpers::jwt::generate_token;
use crate::helpers::response::ApiResponse;
use crate::modules::auth::dto::{SigninRequest, SignupRequest};
use crate::{errors::AppError, state::AppState};
use actix_web::cookie::time::Duration;
use actix_web::cookie::{Cookie, SameSite};
use actix_web::{HttpResponse, web};
use solana_sdk::signer::{Signer, keypair::Keypair};
use uuid::Uuid;

pub async fn signup(
  state: web::Data<AppState>,
  body: web::Json<SignupRequest>,
) -> Result<HttpResponse, AppError> {
  let body = body.into_inner();
  let hashed_password = hash_password(body.password).map_err(|_e| AppError::Conflict)?;
  let keypair = Keypair::new();
  let encryption_key = load_encryption_key(&state.config.encryption_key)?;
  let ecncrypted_private_key = encrypt_private_key(&keypair.to_base58_string(), &encryption_key)?;

  println!("private key: {:?}", keypair.to_base58_string());
  println!("public key: {:?}", keypair.pubkey().to_string());
  let user_id = Uuid::new_v4();
  state
    .auth
    .register_user(
      &state,
      user_id,
      body.name,
      body.email,
      hashed_password,
      keypair.pubkey().to_string(),
      ecncrypted_private_key,
    )
    .await?;

  Ok(HttpResponse::Created().json(ApiResponse::<()> {
    success: true,
    message: String::from("Signup successful"),
    data: None,
  }))
}

pub async fn signin(
  state: web::Data<AppState>,
  body: web::Json<SigninRequest>,
) -> Result<HttpResponse, AppError> {
  let body = body.into_inner();
  let user = state.auth.find_user(body.email).await?;
  let is_verifed =
    verify_password(body.password, &user.password).map_err(|_e| AppError::Conflict)?;
  if !is_verifed {
    Err(AppError::InvalidCredentials)
  } else {
    let token = generate_token(user.id.to_string(), &state.config.jwt_secret);
    let cookie = Cookie::build("access_token", token)
      .http_only(true)
      .secure(false)
      .same_site(SameSite::Lax)
      .path("/")
      .max_age(Duration::hours(24))
      .finish();
    Ok(HttpResponse::Ok().cookie(cookie).json(ApiResponse::<()> {
      message: String::from("Signin successful"),
      success: true,
      data: None,
    }))
  }
}

pub async fn logout() -> Result<HttpResponse, AppError> {
  let cookie = Cookie::build("access_token", "")
    .http_only(true)
    .secure(false)
    .same_site(SameSite::Lax)
    .path("/")
    .max_age(Duration::hours(24))
    .finish();
  Ok(HttpResponse::Ok().cookie(cookie).json(ApiResponse::<()> {
    message: String::from("Logout successful"),
    success: true,
    data: None,
  }))
}
