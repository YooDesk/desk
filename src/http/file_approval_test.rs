use super::{header, run_endpoint, Body, HeaderMap, Response};
use crate::business::desk_session::tests::{file_confirmation_session, file_connection};
use crate::desk::engine::rpc;
use crate::json::ApiError;
use axum::{extract::WebSocketUpgrade, routing::get, Router};
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use std::sync::Arc;
use std::time::Duration;
use tokio_tungstenite::{tungstenite::Message, WebSocketStream};

struct TestWorker;

impl rpc::Transport for TestWorker {
    fn request(&self, op: &str, _: Value) -> Result<rpc::Reply, ApiError> {
        assert_eq!(op, "subscribe");
        Ok(rpc::Reply::default())
    }

    fn close(&self) {}
}

async fn data(response: Response) -> Value {
    assert!(response.status().is_success());
    let bytes = axum::body::to_bytes(response.into_body(), 8192).await.unwrap();
    serde_json::from_slice::<Value>(&bytes).unwrap()["data"].take()
}

async fn decide<Socket: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin>(
    socket: &mut WebSocketStream<Socket>,
    session: uuid::Uuid,
    direction: &str,
    allow: bool,
    audit: bool,
) {
    let text = socket.next().await.unwrap().unwrap().into_text().unwrap();
    let prompt: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(prompt["type"], "file_approval");
    assert_eq!(prompt["session"], session.to_string());
    assert_eq!(prompt["direction"], direction);
    let answer = json!({"id":prompt["id"], "allow":allow, "audit":audit});
    socket.send(Message::Text(answer.to_string().into())).await.unwrap();
    let receipt = socket.next().await.unwrap().unwrap().into_text().unwrap();
    assert_eq!(serde_json::from_str::<Value>(&receipt).unwrap(),
        json!({"type":"file_ack", "id":prompt["id"], "allow":allow, "audit":audit}));
}

#[test]
fn native_file_roundtrip_with_websocket_consent() {
    let marker = crate::product_env::name("TEST_FILE_ROUNDTRIP");
    let root_key = crate::product_env::name("DESK_FILE_ROOT");
    if let Ok(value) = std::env::var(&marker) {
        let id = uuid::Uuid::parse_str(&value).unwrap();
        let root = std::env::temp_dir().join(format!("desk-consent-{id}"));
        assert_eq!(std::env::var_os(root_key).unwrap(), root.as_os_str());
        assert_eq!(std::fs::read_dir(&root).unwrap().count(), 0);
        tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap().block_on(async {
            let audit = std::env::var_os("AUTH_TEST_FILE_AUDIT").as_deref() == Some(std::ffi::OsStr::new("1"));
            tokio::time::timeout(Duration::from_secs(15), exercise(&root, audit)).await.unwrap();
        });
        return;
    }
    for audit in ["0", "1"] {
        let id = uuid::Uuid::new_v4();
        let root = std::env::temp_dir().join(format!("desk-consent-{id}"));
        std::fs::create_dir(&root).unwrap();
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "http::desk::file_approval_test::native_file_roundtrip_with_websocket_consent", "--nocapture"])
            .env(&marker, id.to_string()).env(&root_key, &root).env("AUTH_TEST_FILE_AUDIT", audit).status().unwrap();
        assert!(status.success());
        assert_eq!(std::fs::read(root.join("approved.bin")).unwrap(), payload());
        std::fs::remove_file(root.join("approved.bin")).unwrap();
        std::fs::remove_dir(root).unwrap();
    }
}

fn payload() -> Vec<u8> {
    (0..=255).cycle().take(crate::desk::FILE_BLOCK_BYTES * 2 + 37).collect()
}

async fn approval_channel(manager: &crate::business::DeskSessionManager) -> (
    tokio::task::JoinHandle<()>,
    WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>,
) {
    let broker = manager.file_approvals.clone();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let app = Router::new().route("/", get(move |upgrade: WebSocketUpgrade| async move {
        upgrade.on_upgrade(move |socket| async move { broker.serve(socket).await })
    }));
    let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let (mut socket, _) = tokio_tungstenite::connect_async(format!("ws://{address}/")).await.unwrap();
    assert_eq!(socket.next().await.unwrap().unwrap().into_text().unwrap(), r#"{"type":"file_ready"}"#);
    (server, socket)
}

async fn exercise(root: &std::path::Path, audit: bool) {
    let (manager, session, context) = file_confirmation_session().await;
    let conn = file_connection(&session);
    rpc::set_transport(Some(Arc::new(TestWorker)));
    rpc::call("subscribe", json!({"conn":conn})).unwrap().unwrap();
    let (server, mut socket) = approval_channel(&manager).await;
    let headers = HeaderMap::new();
    let endpoint = |request: Value| run_endpoint(session.clone(), &context, &headers, Body::from(request.to_string()), "fixture");
    let bytes = payload();
    let upload = || endpoint(json!({"action":"files.upload", "root_id":"default", "path":"approved.bin", "size":bytes.len(), "audit":true}));
    assert_eq!(endpoint(json!({"action":"files.upload", "path":"bad.bin", "size":1, "audit":1})).await.unwrap_err().status, 400);
    assert_eq!(endpoint(json!({"action":"files.cancel", "transfer_id":1, "audit":true})).await.unwrap_err().status, 400);
    let (rejected, ()) = tokio::join!(upload(), decide(&mut socket, session.id(), "files.write", false, false));
    assert_eq!(rejected.unwrap_err().status, 403);
    assert_eq!(std::fs::read_dir(root).unwrap().count(), 0);
    let (accepted, ()) = tokio::join!(upload(), decide(&mut socket, session.id(), "files.write", true, audit));
    let transfer = data(accepted.unwrap()).await["transfer_id"].as_i64().unwrap();
    let mut binary = HeaderMap::new();
    binary.insert(header::CONTENT_TYPE, "application/octet-stream".parse().unwrap());
    binary.insert("x-desk-transfer-id", transfer.to_string().parse().unwrap());
    let written = run_endpoint(session.clone(), &context, &binary, Body::from(bytes.clone()), "fixture").await.unwrap();
    assert_eq!(data(written).await["offset"], bytes.len());
    assert!(!root.join("approved.bin").exists());
    assert!(manager.audit.next(None)["pending"].is_null());
    let commit = endpoint(json!({"action":"files.commit", "transfer_id":transfer})).await.unwrap();
    assert_eq!(data(commit).await["committed"], true);
    assert_eq!(std::fs::read(root.join("approved.bin")).unwrap(), bytes);
    let download = || endpoint(json!({"action":"files.download", "root_id":"default", "path":"approved.bin", "audit":true}));
    let (rejected, ()) = tokio::join!(download(), decide(&mut socket, session.id(), "files.read", false, false));
    assert_eq!(rejected.unwrap_err().status, 403);
    let (accepted, ()) = tokio::join!(download(), decide(&mut socket, session.id(), "files.read", true, audit));
    let download = data(accepted.unwrap()).await;
    assert_eq!(download["size"], bytes.len());
    let request = json!({"action":"files.read", "transfer_id":download["transfer_id"], "offset":0});
    let mut read = HeaderMap::new();
    read.insert(header::ACCEPT, "application/octet-stream".parse().unwrap());
    let response = run_endpoint(session.clone(), &context, &read, Body::from(request.to_string()), "fixture").await.unwrap();
    assert_eq!(axum::body::to_bytes(response.into_body(), bytes.len()).await.unwrap().as_ref(), bytes);
    let listing = data(endpoint(json!({"action":"files.list", "path":""})).await.unwrap()).await;
    assert_eq!(listing["file_audit_available"], true);
    let staged = endpoint(json!({"action":"files.upload", "path":"cancel.bin", "size":8, "audit":true})).await.unwrap();
    let canceled = data(staged).await["transfer_id"].as_i64().unwrap();
    let cancel = endpoint(json!({"action":"files.cancel", "transfer_id":canceled})).await.unwrap();
    assert_eq!(data(cancel).await["cancelled"], true);
    for (name, audit) in [("incomplete.bin", true), ("private.bin", false)] {
        let staged = endpoint(json!({"action":"files.upload", "path":name, "size":8, "audit":audit})).await.unwrap();
        let id = data(staged).await["transfer_id"].as_i64().unwrap();
        assert_eq!(endpoint(json!({"action":"files.commit", "transfer_id":id})).await.unwrap_err().status, 409);
        endpoint(json!({"action":"files.cancel", "transfer_id":id})).await.unwrap();
    }
    let mut row = manager.audit.next(None);
    let mut ids = std::collections::HashSet::new();
    let mut events = Vec::new();
    for (direction, name, size, result) in [
        ("viewer_to_host", "approved.bin", bytes.len(), "success"),
        ("host_to_viewer", "approved.bin", bytes.len(), "success"),
        ("viewer_to_host", "cancel.bin", 8, "cancelled"),
        ("viewer_to_host", "incomplete.bin", 8, "failed"),
    ].into_iter().filter(|_| audit) {
        let event = &row["pending"]["event"];
        assert_eq!(event["kind"], "file");
        assert_eq!(event["segment_id"], session.id().simple().to_string());
        let file = &event["file"];
        assert_eq!(file.as_object().unwrap().len(), 5);
        assert_eq!(file["name"], name);
        assert_eq!(file["direction"], direction);
        assert_eq!(file["size"], size);
        assert_eq!(file["result"], result);
        assert!(ids.insert(uuid::Uuid::parse_str(file["id"].as_str().unwrap()).unwrap()));
        assert_eq!(row, manager.audit.next(None));
        events.push(event.clone());
        row = manager.audit.next(row["pending"]["id"].as_str());
    }
    assert!(row["pending"].is_null());
    let send = |id| endpoint(json!({"action":"chat.send", "message_id":id, "text":"你好"}));
    send(uuid::Uuid::new_v4()).await.unwrap();
    for allowed in [false, true].into_iter().filter(|allowed| !allowed || audit) {
        let (result, ()) = tokio::join!(
            endpoint(json!({"action":"chat.audit.start"})),
            decide(&mut socket, session.id(), "chat.audit", allowed, allowed)
        );
        if allowed {
            assert_eq!(data(result.unwrap()).await["chat_audit"], true);
        } else {
            assert_eq!(result.unwrap_err().status, 403);
        }
    }
    let read = || endpoint(json!({"action":"chat.read", "after":0}));
    assert_eq!(data(read().await.unwrap()).await["chat_audit"], audit);
    let message = uuid::Uuid::new_v4();
    send(message).await.unwrap();
    send(message).await.unwrap();
    manager.chat_reply("connector:fixture", uuid::Uuid::new_v4(), "reply").unwrap();
    endpoint(json!({"action":"chat.audit.stop"})).await.unwrap();
    assert_eq!(data(read().await.unwrap()).await["chat_audit"], false);
    send(uuid::Uuid::new_v4()).await.unwrap();
    row = manager.audit.next(None);
    for (direction, body) in [("viewer_to_host", "5L2g5aW9"), ("host_to_viewer", "cmVwbHk")].into_iter().filter(|_| audit) {
        let event = &row["pending"]["event"];
        assert_eq!(event["kind"], "chat");
        assert_eq!(event["chat"]["direction"], direction);
        assert_eq!(event["chat"]["text_b64"], body);
        events.push(event.clone());
        row = manager.audit.next(row["pending"]["id"].as_str());
    }
    assert!(row["pending"].is_null());
    if let Some(path) = std::env::var_os("AUTH_TEST_FILE_EVENTS_OUT").filter(|_| audit) {
        let output = std::fs::File::create_new(path).unwrap();
        serde_json::to_writer(output, &events).unwrap();
    }
    assert_eq!(std::fs::read_dir(root).unwrap().count(), 1);
    session.update_access_expiry(std::time::UNIX_EPOCH, 2);
    assert_eq!(upload().await.unwrap_err().status, 409);
    assert_eq!(endpoint(json!({"action":"files.download", "path":"approved.bin"})).await.unwrap_err().status, 409);
    assert_eq!(std::fs::read_dir(root).unwrap().count(), 1);
    server.abort();
}

#[tokio::test]
async fn closing_session_with_pending_write_revokes_prompt() {
    let (manager, session, context) = file_confirmation_session().await;
    let (server, mut socket) = approval_channel(&manager).await;
    let close = async {
        let prompt = socket.next().await.unwrap().unwrap().into_text().unwrap();
        assert_eq!(serde_json::from_str::<Value>(&prompt).unwrap()["direction"], "files.write");
        session.close("client_closed");
    };
    let (result, ()) = tokio::time::timeout(Duration::from_secs(3), async {
        tokio::join!(session.approve_file("files.upload", &context), close)
    }).await.unwrap();
    assert_eq!(result.unwrap_err().message, "session closed");
    let closed = tokio::time::timeout(Duration::from_secs(2), socket.next()).await.unwrap();
    assert!(matches!(closed, None | Some(Err(_)) | Some(Ok(Message::Close(_)))));
    server.abort();
}
