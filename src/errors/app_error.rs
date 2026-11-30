// use actix_web::{HttpResponse, ResponseError, http::StatusCode};
// use serde::Serialize;
// use thiserror::Error;

// #[derive(Debug, Error)]
// pub enum AppError {
//   // 400 - Bad Request
//   #[error("{0}")]
//   Validation(String),

//   #[error("{0}")]
//   BadRequest(String),

//   #[error("Authentication required")]
//   Unauthorized,

//   #[error("Invalid credentials")]
//   InvalidCredentials,

//   #[error("Invalid or expired token")]
//   InvalidToken,

//   #[error("Access forbidden")]
//   Forbidden,

//   #[error("Resource not found")]
//   NotFound,

//   #[error("Resource conflict")]
//   Conflict,

//   #[error("Too many requests")]
//   TooManyRequests,

//   #[error("Internal server error")]
//   InternalServerError,

//   #[error("Service unavailable")]
//   ServiceUnavailable,

//   #[error("Invalid encryption key")]
//   InvalidKey,

//   #[error("Encryption failed")]
//   EncryptionFailed,

//   #[error("Decryption failed: invalid key or corrupted data")]
//   DecryptionFailed,

//   #[error("Invalid encrypted data format")]
//   InvalidFormat,

//   #[error("Invalid base64 data")]
//   InvalidBase64,

//   #[error("Database operation failed")]
//   Database(#[from] sqlx::Error),
// }

// #[derive(Serialize)]
// struct ErrorResponse {
//   error: String,
// }

// impl AppError {
//   fn status(&self) -> StatusCode {
//     match self {
//       Self::Validation(_) | Self::BadRequest(_) => StatusCode::BAD_REQUEST,

//       Self::Unauthorized | Self::InvalidCredentials | Self::InvalidToken => {
//         StatusCode::UNAUTHORIZED
//       }

//       Self::Forbidden => StatusCode::FORBIDDEN,

//       Self::NotFound => StatusCode::NOT_FOUND,

//       Self::Conflict => StatusCode::CONFLICT,

//       Self::TooManyRequests => StatusCode::TOO_MANY_REQUESTS,

//       Self::ServiceUnavailable => StatusCode::SERVICE_UNAVAILABLE,

//       Self::Database(sqlx::Error::Database(error)) if error.code().as_deref() == Some("23505") => {
//         StatusCode::CONFLICT
//       }

//       Self::Database(_) | Self::InternalServerError => StatusCode::INTERNAL_SERVER_ERROR,
//     }
//   }

//   fn public_message(&self) -> String {
//     match self {
//       Self::Validation(message) | Self::BadRequest(message) => message.clone(),

//       Self::Unauthorized => "Authentication required".to_string(),

//       Self::InvalidCredentials => "Invalid credentials".to_string(),

//       Self::InvalidToken => "Invalid or expired token".to_string(),

//       Self::Forbidden => "You do not have permission to perform this action".to_string(),

//       Self::NotFound => "Resource not found".to_string(),

//       Self::Conflict => "Resource already exists".to_string(),

//       Self::TooManyRequests => "Too many requests. Please try again later".to_string(),

//       Self::ServiceUnavailable => "Service temporarily unavailable".to_string(),

//       Self::InternalServerError => "Internal server error".to_string(),

//       Self::Database(sqlx::Error::Database(error)) if error.code().as_deref() == Some("23505") => {
//         "A record with this unique value already exists".to_string()
//       }

//       Self::Database(error) => {
//         log::error!("Database operation failed: {error}");
//         "Internal server error".to_string()
//       }
//     }
//   }
// }

// impl ResponseError for AppError {
//   fn status_code(&self) -> StatusCode {
//     self.status()
//   }

//   fn error_response(&self) -> HttpResponse {
//     HttpResponse::build(self.status()).json(ErrorResponse {
//       error: self.public_message(),
//     })
//   }
// }

use actix_web::{HttpResponse, ResponseError, http::StatusCode};
use serde::Serialize;
use thiserror::Error;

// ============================================================
// Application Errors
// ============================================================

#[derive(Debug, Error)]
pub enum AppError {
  // --------------------------------------------------------
  // 400 - Client Errors
  // --------------------------------------------------------
  #[error("{0}")]
  Validation(String),

  #[error("{0}")]
  BadRequest(String),

  #[error("Payload too large")]
  PayloadTooLarge,

  #[error("Unsupported media type")]
  UnsupportedMediaType,

  // --------------------------------------------------------
  // 401 - Authentication Errors
  // --------------------------------------------------------
  #[error("Authentication required")]
  Unauthorized,

  #[error("Invalid credentials")]
  InvalidCredentials,

  #[error("Invalid or expired token")]
  InvalidToken,

  // --------------------------------------------------------
  // 403 - Authorization Errors
  // --------------------------------------------------------
  #[error("Access forbidden")]
  Forbidden,

  // --------------------------------------------------------
  // 404 - Resource Errors
  // --------------------------------------------------------
  #[error("Resource not found")]
  NotFound,

  // --------------------------------------------------------
  // 409 - Conflict Errors
  // --------------------------------------------------------
  #[error("Resource conflict")]
  Conflict,

  // --------------------------------------------------------
  // 410 - Gone
  // --------------------------------------------------------
  #[error("Resource no longer available")]
  Gone,

  // --------------------------------------------------------
  // 429 - Rate Limiting
  // --------------------------------------------------------
  #[error("Too many requests")]
  TooManyRequests,

  // --------------------------------------------------------
  // 500 - Internal Errors
  // --------------------------------------------------------
  #[error("Internal server error")]
  InternalServerError,

  #[error("Invalid encryption key")]
  InvalidKey,

  #[error("Encryption failed")]
  EncryptionFailed,

  #[error("Decryption failed")]
  DecryptionFailed,

  #[error("Invalid encrypted data format")]
  InvalidFormat,

  #[error("Invalid base64 data")]
  InvalidBase64,

  #[error("Serialization failed")]
  Serialization(#[from] serde_json::Error),

  #[error("I/O operation failed")]
  Io(#[from] std::io::Error),

  #[error("Configuration error: {0}")]
  Configuration(String),

  // --------------------------------------------------------
  // 502 - External Service Errors
  // --------------------------------------------------------
  #[error("External service error: {0}")]
  ExternalService(String),

  // --------------------------------------------------------
  // 503 - Service Availability
  // --------------------------------------------------------
  #[error("Service unavailable")]
  ServiceUnavailable,

  // --------------------------------------------------------
  // 504 - Gateway Timeout
  // --------------------------------------------------------
  #[error("Gateway timeout")]
  GatewayTimeout,

  // --------------------------------------------------------
  // Database Errors
  // --------------------------------------------------------
  #[error("Database operation failed")]
  Database(#[from] sqlx::Error),
}

// ============================================================
// API Error Response
// ============================================================

#[derive(Debug, Serialize)]
struct ErrorResponse {
  error: String,
}

impl AppError {
  fn status(&self) -> StatusCode {
    match self {
      Self::Validation(_) | Self::BadRequest(_) => StatusCode::BAD_REQUEST,

      Self::PayloadTooLarge => StatusCode::PAYLOAD_TOO_LARGE,
      Self::UnsupportedMediaType => StatusCode::UNSUPPORTED_MEDIA_TYPE,

      Self::Unauthorized | Self::InvalidCredentials | Self::InvalidToken => {
        StatusCode::UNAUTHORIZED
      }

      Self::Forbidden => StatusCode::FORBIDDEN,

      Self::NotFound | Self::Database(sqlx::Error::RowNotFound) => StatusCode::NOT_FOUND,

      Self::Conflict => StatusCode::CONFLICT,

      Self::Database(sqlx::Error::Database(error))
        if matches!(error.code().as_deref(), Some("23505" | "23503")) =>
      {
        StatusCode::CONFLICT
      }

      Self::Gone => StatusCode::GONE,
      Self::TooManyRequests => StatusCode::TOO_MANY_REQUESTS,

      Self::ExternalService(_) => StatusCode::BAD_GATEWAY,

      Self::ServiceUnavailable
      | Self::Database(sqlx::Error::PoolTimedOut)
      | Self::Database(sqlx::Error::PoolClosed) => StatusCode::SERVICE_UNAVAILABLE,

      Self::GatewayTimeout => StatusCode::GATEWAY_TIMEOUT,

      _ => StatusCode::INTERNAL_SERVER_ERROR,
    }
  }

  fn public_message(&self) -> String {
    match self {
      Self::Validation(message) | Self::BadRequest(message) => message.clone(),

      Self::Unauthorized => "Authentication required".into(),
      Self::InvalidCredentials => "Invalid credentials".into(),
      Self::InvalidToken => "Invalid or expired token".into(),

      Self::Forbidden => "You do not have permission to perform this action".into(),

      Self::NotFound | Self::Database(sqlx::Error::RowNotFound) => "Resource not found".into(),

      Self::Conflict => "Resource conflict".into(),

      Self::Database(sqlx::Error::Database(error)) if error.code().as_deref() == Some("23505") => {
        "A record with this unique value already exists".into()
      }

      Self::Database(sqlx::Error::Database(error)) if error.code().as_deref() == Some("23503") => {
        "This operation conflicts with related records".into()
      }

      Self::PayloadTooLarge => "Request payload is too large".into(),
      Self::UnsupportedMediaType => "Unsupported media type".into(),
      Self::Gone => "Resource is no longer available".into(),

      Self::TooManyRequests => "Too many requests. Please try again later".into(),

      Self::ExternalService(_) => "An external service is currently unavailable".into(),

      Self::ServiceUnavailable => "Service temporarily unavailable".into(),

      Self::GatewayTimeout => "Gateway timeout".into(),

      _ => "Internal server error".into(),
    }
  }

  /// Logs internal errors without exposing them to clients.
  fn log_error(&self) {
    match self {
      Self::InternalServerError
      | Self::InvalidKey
      | Self::EncryptionFailed
      | Self::DecryptionFailed
      | Self::InvalidFormat
      | Self::InvalidBase64
      | Self::Serialization(_)
      | Self::Io(_)
      | Self::Configuration(_)
      | Self::ExternalService(_)
      | Self::Database(_) => {
        log::error!("Application error: {:?}", self);
      }

      _ => {}
    }
  }
}

impl ResponseError for AppError {
  fn status_code(&self) -> StatusCode {
    self.status()
  }

  fn error_response(&self) -> HttpResponse {
    self.log_error();

    HttpResponse::build(self.status()).json(ErrorResponse {
      error: self.public_message(),
    })
  }
}
