use actix_web::web;

use super::handler::{create_asset, delete_asset, get_asset, get_assets, update_asset};

pub fn configure(cfg: &mut web::ServiceConfig) {
  cfg.service(
    web::scope("/assets")
      .route("", web::post().to(create_asset))
      .route("", web::get().to(get_assets))
      .route("/{id}", web::get().to(get_asset))
      .route("/{id}", web::put().to(update_asset))
      .route("/{id}", web::delete().to(delete_asset)),
  );
}
