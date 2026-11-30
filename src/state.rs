use sqlx::PgPool;

use crate::infrastructure::redis::cache::RedisService;
use crate::modules::auth::service::AuthService;
use crate::modules::keypair::service::KeyPairService;
use crate::modules::orders::engine::MatchingEngine;
// use crate::modules::orders::model::Orderbook;
use crate::modules::users::service::UserService;
use crate::{config::AppConfig, modules::markets::spots::service::SpotService};
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct AppState {
  pub config: AppConfig,
  pub db: PgPool,
  pub users: UserService,
  pub auth: AuthService,
  pub spots: SpotService,
  pub orderbook: Arc<Mutex<MatchingEngine>>,
  pub keypair: KeyPairService,

  pub redis: RedisService,
}
