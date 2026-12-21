use axum::extract::ws::{Message, WebSocket};
use serde::Deserialize;
use serde_json::json;
use std::sync::Mutex;
use std::time::Duration;
use tokio::sync::{mpsc, oneshot};
use uuid::Uuid;

use crate::json::ApiError;

#[derive(Default)]
pub(crate) struct Broker {
    subscriber: Mutex<Option<mpsc::Sender<Prompt>>>,
}

struct Prompt {
    id: Uuid,
    session: Uuid,
    direction: &'static str,
    action: String,
    answer: oneshot::Sender<Decision>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Decision {
    id: Uuid,
    allow: bool,
    audit: bool,
}

#[derive(Default)]
pub(crate) struct Permissions {
    read: tokio::sync::Mutex<Option<bool>>,
    write: tokio::sync::Mutex<Option<bool>>,
}

fn denied() -> ApiError {
    ApiError::forbidden("file approval required")
}

impl Permissions {
    pub(crate) fn audit_allowed(&self, upload: bool) -> bool {
        let permission = if upload { &self.write } else { &self.read };
        permission.try_lock().is_ok_and(|granted| *granted == Some(true))
    }

    pub(crate) async fn approve(
        &self,
        broker: &Broker,
        session: Uuid,
        direction: &'static str,
        action: &str,
    ) -> Result<(), ApiError> {
        let lock = match direction {
            "files.read" | "chat.audit" => &self.read,
            "files.write" => &self.write,
            _ => return Err(denied()),
        };
        let mut granted = lock.try_lock().map_err(|_| denied())?;
        if granted.is_some() {
            return Ok(());
        }
        let (answer, result) = oneshot::channel();
        let prompt = Prompt {
            id: Uuid::new_v4(),
            session,
            direction,
            action: action.to_owned(),
            answer,
        };
        broker.subscriber.lock().map_err(|_| denied())?
            .as_ref().ok_or_else(denied)?
            .try_send(prompt).map_err(|_| denied())?;
        let Ok(Ok(decision)) = tokio::time::timeout(Duration::from_secs(10), result).await else {
            return Err(denied());
        };
        if !decision.allow || (direction == "chat.audit" && !decision.audit) {
            return Err(denied());
        }
        *granted = Some(decision.audit);
        Ok(())
    }
}

impl Broker {
    fn subscribe(&self) -> Option<mpsc::Receiver<Prompt>> {
        let mut current = self.subscriber.lock().ok()?;
        if current.as_ref().is_some_and(|sender| !sender.is_closed()) {
            return None;
        }
        let (sender, receiver) = mpsc::channel(1);
        *current = Some(sender);
        Some(receiver)
    }

    pub(crate) async fn serve(&self, mut socket: WebSocket) {
        let Some(mut prompts) = self.subscribe() else { return };
        if socket.send(Message::Text(r#"{"type":"file_ready"}"#.into())).await.is_err() {
            return;
        }
        loop {
            let mut prompt = tokio::select! {
                incoming = socket.recv() => match incoming {
                    Some(Ok(Message::Ping(_) | Message::Pong(_))) => continue,
                    _ => return,
                },
                next = prompts.recv() => match next {
                    Some(prompt) if !prompt.answer.is_closed() => prompt,
                    Some(_) => continue,
                    None => return,
                },
            };
            let request = json!({"type":"file_approval", "id":prompt.id, "session":prompt.session,
                "direction":prompt.direction, "action":prompt.action});
            if !matches!(tokio::time::timeout(Duration::from_secs(2), socket.send(Message::Text(request.to_string().into()))).await, Ok(Ok(()))) {
                return;
            }
            loop {
                let incoming = tokio::select! {
                    _ = prompt.answer.closed() => return,
                    incoming = socket.recv() => incoming,
                };
                match incoming {
                    Some(Ok(Message::Text(text))) => {
                        let Ok(decision) = serde_json::from_str::<Decision>(&text) else { return };
                        if decision.id != prompt.id || decision.audit && !decision.allow
                            || prompt.direction == "chat.audit" && decision.allow != decision.audit {
                            return;
                        }
                        let receipt = json!({"type":"file_ack", "id":decision.id, "allow":decision.allow, "audit":decision.audit});
                        if prompt.answer.send(decision).is_err() {
                            return;
                        }
                        if !matches!(tokio::time::timeout(Duration::from_secs(2), socket.send(Message::Text(receipt.to_string().into()))).await, Ok(Ok(()))) {
                            return;
                        }
                        break;
                    }
                    Some(Ok(Message::Ping(_) | Message::Pong(_))) => continue,
                    _ => return,
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{extract::WebSocketUpgrade, routing::get, Router};
    use futures_util::{SinkExt, StreamExt};
    use std::sync::Arc;
    use tokio_tungstenite::tungstenite::Message as ClientMessage;

    #[tokio::test]
    async fn websocket_decisions_bind_to_session_direction_and_pending_id() {
        tokio::time::timeout(Duration::from_secs(5), async {
            let broker = Arc::new(Broker::default());
            let first = Permissions::default();
            let second = Permissions::default();
            let session = Uuid::new_v4();
            let other = Uuid::new_v4();
            assert!(first.approve(&broker, session, "files.read", "files.roots").await.is_err());
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            let address = listener.local_addr().unwrap();
            let server = broker.clone();
            let app = Router::new().route("/", get(move |upgrade: WebSocketUpgrade| async move {
                upgrade.on_upgrade(move |socket| async move { server.serve(socket).await })
            }));
            let task = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
            let (mut client, _) = tokio_tungstenite::connect_async(format!("ws://{address}/")).await.unwrap();
            assert_eq!(client.next().await.unwrap().unwrap().into_text().unwrap(), r#"{"type":"file_ready"}"#);
            client.send(ClientMessage::Ping(Vec::new().into())).await.unwrap();
            assert!(matches!(client.next().await, Some(Ok(ClientMessage::Pong(_)))));
            let mut previous = serde_json::Value::Null;
            for (permissions, id, direction, action, allow, stale) in [
                (&first, session, "files.read", "files.roots", false, false),
                (&first, session, "files.read", "files.list", true, false),
                (&first, session, "files.write", "files.upload", false, false),
                (&second, other, "files.read", "files.download", true, true),
            ] {
                let answer = async {
                    let frame = client.next().await.unwrap().unwrap().into_text().unwrap();
                    let prompt: serde_json::Value = serde_json::from_str(&frame).unwrap();
                    assert_eq!(prompt["session"], id.to_string());
                    assert_eq!(prompt["direction"], direction);
                    assert_eq!(prompt["action"], action);
                    assert_ne!(prompt["id"], previous);
                    assert!(permissions.approve(&broker, id, direction, action).await.is_err());
                    let decision = json!({"id":if stale { &previous } else { &prompt["id"] },"allow":allow,"audit":false});
                    previous = prompt["id"].clone();
                    client.send(ClientMessage::Text(decision.to_string().into())).await.unwrap();
                    if !stale {
                        let reply = client.next().await.unwrap().unwrap().into_text().unwrap();
                        assert_eq!(serde_json::from_str::<serde_json::Value>(&reply).unwrap(),
                            json!({"type":"file_ack", "id":previous, "allow":allow,"audit":false}));
                    }
                };
                let (result, ()) = tokio::join!(permissions.approve(&broker, id, direction, action), answer);
                assert_eq!(result.is_ok(), allow && !stale);
            }
            assert!(first.approve(&broker, session, "files.read", "files.download").await.is_ok());
            assert!(!first.audit_allowed(false));
            assert!(!first.audit_allowed(true));
            assert!(first.approve(&broker, session, "files.write", "files.create").await.is_err());
            task.abort();
        }).await.unwrap();
    }

    #[tokio::test]
    async fn disconnect_and_cancel_do_not_cache_consent() {
        let broker = Broker::default();
        let mut prompts = broker.subscribe().unwrap();
        assert!(broker.subscribe().is_none());
        let permissions = Permissions::default();
        let session = Uuid::new_v4();
        let request = || permissions.approve(&broker, session, "files.write", "files.write");
        let canceled = tokio::select! {
            _ = request() => panic!("unexpected approval"),
            next = prompts.recv() => next.unwrap(),
        };
        assert!(canceled.answer.send(Decision { id: canceled.id, allow: true, audit: true }).is_err());
        let (result, ()) = tokio::join!(request(), async {
            drop(prompts.recv().await.unwrap());
            drop(prompts);
        });
        assert!(result.is_err());
        assert!(request().await.is_err());
        assert!(broker.subscribe().is_some());
    }
}
