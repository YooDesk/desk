#[path = "../../frontend/rust/backend/http/auth.rs"]
mod auth;
mod desk;
#[path = "../../frontend/rust/backend/http/response.rs"]
mod response;
use axum::{
    routing::{any, get, post},
    Router,
};
#[cfg(feature = "desk-engine")]
pub(crate) use desk::{clipboard_from_binary, clipboard_to_binary};
pub use response::ApiResponse;
use std::sync::Arc;
#[path = "../../frontend/rust/backend/http/state.rs"]
mod state;
pub use state::{peer_addr, AppState};

pub fn router(state: Arc<AppState>) -> Router {
    let desk_api = Router::new()
        .route("/capabilities/", get(desk::capabilities))
        .route("/displays/", get(desk::displays))
        .route(
            "/sessions/",
            post(desk::create_session).get(desk::list_sessions),
        )
        .route(
            "/sessions/{session_id}/",
            get(desk::get_session).delete(desk::close_session),
        )
        .route(
            "/sessions/{session_id}/stream-tickets/",
            post(desk::create_ticket),
        )
        .route("/sessions/{session_id}/events/", any(desk::events_ws))
        .route("/sessions/{session_id}/stream/", any(desk::stream_ws))
        .route("/sessions/{session_id}/input/", post(desk::input))
        .route("/sessions/{session_id}/endpoint/", post(desk::endpoint))
        .route(
            "/sessions/{session_id}/clipboard/",
            get(desk::clipboard)
                .post(desk::clipboard)
                .layer(axum::extract::DefaultBodyLimit::max(
                    crate::clipboard_wire::MAX_BYTES + crate::clipboard_wire::HEADER,
                )),
        );

    Router::new()
        .route(
            &format!("{}/internal/v2/connector-intranet-file-approvals/", state.product_prefix()),
            get(file_approvals),
        )
        .nest(
            &format!("{}/webclient/desk/api/v2", state.product_prefix()),
            desk_api,
        )
        .with_state(state)
}

async fn file_approvals(
    axum::extract::State(state): axum::extract::State<Arc<AppState>>,
    upgrade: axum::extract::WebSocketUpgrade,
) -> axum::response::Response {
    let broker = state.business.desk.file_approvals.clone();
    upgrade.max_frame_size(1024).max_message_size(1024)
        .on_upgrade(move |socket| async move { broker.serve(socket).await })
}

#[path = "../../frontend/rust/backend/http/websocket.rs"]
mod websocket;
pub(crate) use websocket::send_ws_message;
pub(crate) use websocket::WsWriteError;

mod media_lane;
mod media_recovery;
#[allow(dead_code)] // Unadvertised v2 candidate; not reachable from v1 controls.
mod media_discard_v2;
#[allow(dead_code)] // Host v2 source classification, awaiting stream wiring.
mod media_source_v2;
#[allow(dead_code)]
mod media_stream_v2;

#[allow(dead_code)]
mod media_stream_trace;
