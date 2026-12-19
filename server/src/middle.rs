use crate::server_fn::PlayerStateVariable;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::middleware::Next;
use axum::response::Response;

pub async fn player_playing(
    State(p_state): PlayerStateVariable,
    request: Request,
    next: Next,
) -> Response {
    if !p_state.lock().await.playing {
        return Response::builder()
            .status(StatusCode::NOT_FOUND)
            .body(axum::body::Body::empty())
            .unwrap();
    }

    next.run(request).await
}
