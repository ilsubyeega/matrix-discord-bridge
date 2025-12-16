use axum::{
    Router,
    extract::{self, State},
    middleware, response,
    routing::{get, post, put},
};
use matrix_discord_bridge::AppState;

mod matrix;

fn matrix_router(state: AppState) -> Router<AppState> {
    Router::new()
        .route("/app/v1/ping", post(matrix::send_ping))
        .route("/app/v1/transactions/{txnId}", put(matrix::push_events))
        .route("/app/v1/users/{userId}", get(matrix::query_user_id))
        .route("/app/v1/rooms/{roomAlias}", get(matrix::query_room_alias))
        .route("/app/v1/thirdparty/protocol/{protocol}", get(matrix::get_protocol))
        .route("/app/v1/thirdparty/user", get(matrix::get_user_for_user_id))
        .route("/app/v1/thirdparty/user/{protocol}", get(matrix::get_user_for_protocol))
        .route("/app/v1/thirdparty/location", get(matrix::get_location_for_room_alias))
        .route("/app/v1/thirdparty/location/{protocol}", get(matrix::get_location_for_protocol))
        .fallback(matrix::fallback)
        .layer(middleware::from_fn_with_state(
            state.clone(),
            matrix::auth_middleware,
        ))
        .with_state(state)
}

fn t() {
    let api_router = Router::<AppState>::new().route("/v1a", get(|| async {}));

    let app = Router::new()
        .nest("/_matrix", matrix_router())
        .nest("/api", api_router);
}
