use axum::{
    Json,
    extract::{self, State},
    http::StatusCode,
    middleware,
    response::{self, IntoResponse},
};
use matrix_discord_bridge::AppState;
use serde_json::json;

/// As per 1.2.3. Unknown routes.
pub async fn fallback() -> impl IntoResponse {
    (
        StatusCode::NOT_FOUND,
        Json(json!({
            "errcode": "M_NOT_FOUND",
            "error": "The requested resource was not found."
        })),
    )
}

/// Middleware for Matrix authentication
///
/// As per 1.2.1 Authorization
///
/// This middleware extracts bearer token from `Authorization`
/// header and comparing with to the `hs_token`.
pub async fn auth_middleware(
    State(state): State<AppState>,
    request: extract::Request,
    next: middleware::Next,
) -> response::Response {
    let token = request
        .headers()
        .get("Authorization")
        .and_then(|h| h.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "));

    if token != Some(&state.hs_token) {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({
                "errcode": "M_FORBIDDEN"
            })),
        )
            .into_response();
    }

    // Authentication logic here
    next.run(request).await
}

/// As per 1.2.5 Pinging
///
/// App service requests ping first (with transcation_id)
/// -> Home server requests app service to ping with same id.
pub async fn send_ping() -> impl IntoResponse {
    // The provided `hs_token` is valid and the
    // ping request was successful.
    // 
    // We already validated the token in the middleware.
    StatusCode::OK
}

/// As per 1.2.4 Pushing events
///
/// MUST RETURN A OK AFTER PROCESSING THE EVENTS, NOT QUEUED.
///
/// Home server may request again with same transaction id
/// if it failed to being ack.
pub async fn push_events() -> impl IntoResponse {
    StatusCode::OK
}

/// As per 1.2.6 Querying
///
/// Check whether the user ID or room alias is managed
/// by this application service.
pub async fn query_user_id() -> impl IntoResponse {
    StatusCode::OK
}

/// As per 1.2.6 Querying
///
/// Check whether the user ID or room alias is managed
/// by this application service.
pub async fn query_room_alias() -> impl IntoResponse {
    StatusCode::OK
}

/// As per 1.2.7 Third-party networks
///
/// Get protocol information/metadata by protocol ID.
pub async fn get_protocol() -> impl IntoResponse {
    StatusCode::OK
}

/// As per 1.2.7 Third-party networks
/// Retrive an array of third-party users from a Matrix user ID.
pub async fn get_user_for_user_id() -> impl IntoResponse {
    StatusCode::OK
}

/// As per 1.2.7 Third-party networks
/// Get users by protocol and optional fields filtering.
pub async fn get_user_for_protocol() -> impl IntoResponse {
    StatusCode::OK
}

/// As per 1.2.7 Third-party networks
///
/// Get protocol fields by matrix alias.
pub async fn get_location_for_room_alias() -> impl IntoResponse {
    StatusCode::OK
}

/// As per 1.2.7 Third-party networks
///
/// Get list of locations for a given protocol.
pub async fn get_location_for_protocol() -> impl IntoResponse {
    StatusCode::OK
}
