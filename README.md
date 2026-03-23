# http-middleware

Shared HTTP middleware for cross-cutting concerns.

## Purpose

This crate provides reusable middleware for common HTTP concerns:
- Request ID correlation for distributed tracing
- CORS (Cross-Origin Resource Sharing) protection
- Security headers (CSP, XSS protection, clickjacking prevention)

## Design Philosophy

Middleware should be:
- **Composable**: Easy to combine and layer
- **Configurable**: Clear configuration structs
- **Framework-agnostic**: Where possible, avoid framework-specific state
- **Observable**: Integrate with tracing

## Usage

### Request ID Middleware

```rust
use axum::Router;
use http_middleware::request_id::request_id_layer;

let app = Router::new()
    .route("/api/endpoint", get(handler))
    .layer(request_id_layer());
```

### CORS Middleware

```rust
use http_middleware::{cors::CorsConfig, cors::cors_layer};

let config = CorsConfig::development();
let app = Router::new()
    .route("/api/endpoint", get(handler))
    .layer(cors_layer(config));
```

### Security Headers Middleware

```rust
use http_middleware::{security_headers::SecurityHeadersConfig, security_headers::security_headers_layer};

let config = SecurityHeadersConfig::production();
let app = Router::new()
    .route("/api/endpoint", get(handler))
    .layer(security_headers_layer(config));
```

## Configuration

### CORS Configuration

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `allowed_origins` | `Vec<String>` | `["http://localhost:3000", "http://localhost:8080"]` | Allowed origins |
| `allowed_methods` | `Vec<String>` | `["GET", "POST", "PUT", "DELETE", "OPTIONS", "PATCH"]` | Allowed HTTP methods |
| `allow_credentials` | `bool` | `false` | Allow credentials |

### Security Headers Configuration

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `x_frame_options` | `String` | `"DENY"` | Clickjacking protection |
| `x_content_type_options` | `String` | `"nosniff"` | MIME sniffing prevention |
| `strict_transport_security` | `Option<String>` | 1 year HSTS | HTTPS enforcement |
