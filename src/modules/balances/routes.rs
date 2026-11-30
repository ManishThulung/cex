use actix_web::middleware::from_fn;
use actix_web::web;

use crate::middlewares::auth::auth_middleware;
use crate::modules::balances::handler::credit_balance;

use super::handler::{create_balance, get_balance, get_balances};

pub fn configure(cfg: &mut web::ServiceConfig) {
  cfg.service(
    web::scope("/balances")
      .wrap(from_fn(auth_middleware))
      .route("", web::get().to(get_balances))
      .route("/load", web::post().to(credit_balance))
      .route("/{asset_id}", web::get().to(get_balance))
      .route("/{asset_id}", web::post().to(create_balance)),
  );
}
