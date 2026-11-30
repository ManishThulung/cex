use actix_web::{HttpResponse, web};

use crate::state::AppState;

use super::{
  dto::{CreateAssetRequest, UpdateAssetRequest},
  service::AssetError,
};

fn handle_error(error: AssetError) -> HttpResponse {
  match error {
    AssetError::Validation(message) => HttpResponse::BadRequest().json(serde_json::json!({
        "message": message
    })),
    AssetError::NotFound => HttpResponse::NotFound().json(serde_json::json!({
        "message": "Asset not found"
    })),
    AssetError::Database(error) => {
      log::error!("Asset database error: {error}");

      HttpResponse::InternalServerError().json(serde_json::json!({
          "message": "Internal server error"
      }))
    }
  }
}

pub async fn create_asset(
  state: web::Data<AppState>,
  body: web::Json<CreateAssetRequest>,
) -> HttpResponse {
  match state.assets.create(body.into_inner()).await {
    Ok(asset) => HttpResponse::Created().json(asset),
    Err(error) => handle_error(error),
  }
}

pub async fn get_assets(state: web::Data<AppState>) -> HttpResponse {
  match state.assets.find_all().await {
    Ok(assets) => HttpResponse::Ok().json(assets),
    Err(error) => handle_error(error),
  }
}

pub async fn get_asset(state: web::Data<AppState>, id: web::Path<i16>) -> HttpResponse {
  match state.assets.find_by_id(id.into_inner()).await {
    Ok(asset) => HttpResponse::Ok().json(asset),
    Err(error) => handle_error(error),
  }
}

pub async fn update_asset(
  state: web::Data<AppState>,
  id: web::Path<i16>,
  body: web::Json<UpdateAssetRequest>,
) -> HttpResponse {
  match state
    .assets
    .update(id.into_inner(), body.into_inner())
    .await
  {
    Ok(asset) => HttpResponse::Ok().json(asset),
    Err(error) => handle_error(error),
  }
}

pub async fn delete_asset(state: web::Data<AppState>, id: web::Path<i16>) -> HttpResponse {
  match state.assets.delete(id.into_inner()).await {
    Ok(()) => HttpResponse::NoContent().finish(),
    Err(error) => handle_error(error),
  }
}
