//! Request ID correlation middleware
//!
//! This middleware implements distributed tracing correlation.

use axum::{
    extract::Request,
    http::{HeaderValue, header::HeaderName},
    middleware::{Next, from_fn},
    response::Response,
};
use tracing::Span;
use uuid::Uuid;

pub const REQUEST_ID_HEADER: &str = "X-Request-ID";

#[derive(Debug, Clone)]
pub struct RequestId(String);

impl RequestId {
    pub fn new(id: String) -> Self {
        Self(id)
    }

    pub fn generate() -> Self {
        Self(Uuid::new_v4().to_string())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for RequestId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

pub async fn request_id_middleware(request: Request, next: Next) -> Response {
    let request_id = extract_or_generate_request_id(&request);
    Span::current().record("request_id", &request_id.as_str());
    let mut request = request;
    request.extensions_mut().insert(request_id.clone());
    let mut response = next.run(request).await;
    response.headers_mut().insert(
        HeaderName::from_static("x-request-id"),
        HeaderValue::from_str(request_id.as_str()).unwrap(),
    );
    response
}

fn extract_or_generate_request_id(request: &Request) -> RequestId {
    request
        .headers()
        .get(REQUEST_ID_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(|s| RequestId::new(s.to_string()))
        .unwrap_or_else(RequestId::generate)
}

pub fn request_id_layer() -> impl Fn(Request, Next) -> std::future::Ready<Response> + Clone {
    from_fn(request_id_middleware)
}
