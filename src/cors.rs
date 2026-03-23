//! CORS (Cross-Origin Resource Sharing) middleware
//!
//! This module provides CORS configuration to control cross-origin requests
//! and prevent unauthorized access from different domains.

use axum::{
    extract::Request,
    http::{HeaderValue, Method, StatusCode, header},
    middleware::Next,
    response::Response,
};
use serde::{Deserialize, Serialize};

/// CORS configuration structure
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct CorsConfig {
    /// List of allowed origins
    pub allowed_origins: Vec<String>,
    /// List of allowed HTTP methods
    pub allowed_methods: Vec<String>,
    /// List of allowed headers
    pub allowed_headers: Vec<String>,
    /// List of exposed headers for clients
    pub exposed_headers: Vec<String>,
    /// Whether credentials are allowed
    pub allow_credentials: bool,
    /// Max age for preflight requests (in seconds)
    pub max_age: Option<u64>,
    /// Whether CORS is enabled
    pub enabled: bool,
}

impl Default for CorsConfig {
    fn default() -> Self {
        Self {
            allowed_origins: vec![
                "http://localhost:3000".to_string(),
                "http://localhost:8080".to_string(),
            ],
            allowed_methods: vec![
                "GET".to_string(),
                "POST".to_string(),
                "PUT".to_string(),
                "DELETE".to_string(),
                "OPTIONS".to_string(),
                "PATCH".to_string(),
            ],
            allowed_headers: vec![
                "authorization".to_string(),
                "content-type".to_string(),
                "x-request-id".to_string(),
                "accept".to_string(),
                "origin".to_string(),
            ],
            exposed_headers: vec!["x-request-id".to_string()],
            allow_credentials: false,
            max_age: Some(86400),
            enabled: true,
        }
    }
}

impl CorsConfig {
    pub fn development() -> Self {
        Self {
            allowed_origins: vec![
                "http://localhost:3000".to_string(),
                "http://localhost:8080".to_string(),
            ],
            ..Default::default()
        }
    }

    pub fn production(allowed_origins: Vec<String>) -> Self {
        Self { allowed_origins, allow_credentials: false, ..Default::default() }
    }
}

pub async fn cors_layer(request: Request, next: Next) -> Response {
    next.run(request).await
}
