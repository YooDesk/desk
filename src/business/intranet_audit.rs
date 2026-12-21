use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::VecDeque;
use std::sync::Mutex;
use std::time::SystemTime;

#[derive(Default)]
pub(crate) struct AuditQueue(Mutex<VecDeque<Value>>);

#[derive(Default)]
pub(crate) struct Transfers(std::collections::HashMap<i32, Transfer>);

struct Transfer {
    name: String,
    size: u64,
    upload: bool,
    failed: bool,
}

impl Transfers {
    pub fn begin(&mut self, request: &Value, response: &Value) {
        let Some(id) = response["transfer_id"]
            .as_i64()
            .and_then(|value| i32::try_from(value).ok())
        else {
            return;
        };
        let Some(size) = response["size"].as_u64() else {
            return;
        };
        let Some(path) = request["path"].as_str() else {
            return;
        };
        let name = response["name"]
            .as_str()
            .unwrap_or_else(|| path.rsplit(['/', '\\']).next().unwrap_or_default());
        if self.0.len() < 4 && valid_name(name) && size <= i64::MAX as u64 {
            self.0.insert(
                id,
                Transfer {
                    name: name.into(),
                    size,
                    upload: request["action"] == "files.upload",
                    failed: false,
                },
            );
        }
    }

    pub fn failed(&mut self, id: i32) {
        if let Some(transfer) = self.0.get_mut(&id) {
            transfer.failed = true;
        }
    }

    pub fn finish(
        &mut self,
        id: i32,
        result: &str,
        name: Option<&str>,
        session: &super::desk_session::DeskSession,
    ) {
        let Some(transfer) = self.0.remove(&id) else {
            return;
        };
        let name = name.unwrap_or(&transfer.name);
        if !valid_name(name) {
            return;
        }
        let result = if transfer.failed && result == "cancelled" {
            "failed"
        } else {
            result
        };
        session.record_file(json!({
            "id": uuid::Uuid::new_v4().simple().to_string(),
            "name": name, "size": transfer.size, "result": result,
            "direction": if transfer.upload { "viewer_to_host" } else { "host_to_viewer" }
        }));
    }

    pub fn close(&mut self, session: &super::desk_session::DeskSession) {
        while let Some(id) = self.0.keys().next().copied() {
            self.finish(id, "cancelled", None, session);
        }
    }
}

fn valid_name(name: &str) -> bool {
    name.len() <= 4096
        && !matches!(name.trim(), "" | "." | "..")
        && !name
            .chars()
            .any(|ch| ch.is_control() || matches!(ch, '/' | '\\' | ':' | '"'))
}

impl AuditQueue {
    pub fn record(
        &self,
        principal: &str,
        segment: uuid::Uuid,
        at: SystemTime,
        reason: Option<&str>,
    ) {
        self.enqueue(principal, segment, at, reason, None);
    }

    pub fn record_file(&self, principal: &str, segment: uuid::Uuid, file: Value) {
        self.enqueue(principal, segment, SystemTime::now(), None, Some(("file", file)));
    }

    pub fn record_chat(&self, principal: &str, segment: uuid::Uuid, message: &super::chat::ChatMessage) {
        let chat = json!({
            "id": message.message_id.simple().to_string(),
            "direction": if message.sender == "host" { "host_to_viewer" } else { "viewer_to_host" },
            "text_b64": URL_SAFE_NO_PAD.encode(message.text.as_bytes())
        });
        self.enqueue(principal, segment, SystemTime::now(), None, Some(("chat", chat)));
    }

    fn enqueue(
        &self,
        principal: &str,
        segment: uuid::Uuid,
        at: SystemTime,
        reason: Option<&str>,
        detail: Option<(&str, Value)>,
    ) {
        let Some(remote) = principal.strip_prefix("connector:") else {
            return;
        };
        let timestamp = at
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;
        let mut pending = self.0.lock().unwrap_or_else(|err| err.into_inner());
        let (kind, limit) = match (&detail, reason.is_some()) {
            (Some((kind, _)), _) => (*kind, 3072),
            (_, true) => ("end", 4096),
            _ => ("start", 3584),
        };
        if pending.len() >= limit {
            tracing::warn!("desktop audit queue full");
            return;
        }
        let reason = reason
            .map(|value| {
                if (1..=64).contains(&value.len())
                    && value.as_bytes()[0].is_ascii_lowercase()
                    && value.bytes().all(|byte| {
                        byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_'
                    })
                {
                    value
                } else {
                    "other"
                }
            })
            .unwrap_or("");
        let mut event = json!({
                "authorization_hash": URL_SAFE_NO_PAD.encode(Sha256::digest(remote.as_bytes())),
                "segment_id": segment.simple().to_string(), "timestamp_ms": timestamp,
                "kind": kind, "reason": reason
        });
        if let Some((key, value)) = detail {
            event[key] = value;
        }
        pending.push_back(json!({"id": uuid::Uuid::new_v4(), "event": event}));
    }

    #[cfg(test)]
    pub fn next(&self, ack: Option<&str>) -> Value {
        self.take_next(ack, "all")
    }

    pub fn take_next(&self, ack: Option<&str>, filter: &str) -> Value {
        let mut pending = self.0.lock().unwrap_or_else(|err| err.into_inner());
        if let Some(id) = ack {
            if pending.front().is_some_and(|row| row["id"] == id) {
                pending.pop_front();
            }
        }
        if filter != "all" {
            let Some(index) = pending.iter().position(|row| {
                let kind = &row["event"]["kind"];
                kind == "end" || (filter == "lifecycle" && kind == "start")
            }) else {
                return json!({"pending":null});
            };
            if index != 0 {
                if let Some(selected) = pending.remove(index) {
                    pending.push_front(selected);
                }
            }
        }
        json!({"pending": pending.front()})
    }
}

#[test]
fn reserved_capacity_drains_end_without_acknowledging_start() {
    let queue = AuditQueue::default();
    let segment = uuid::Uuid::new_v4();
    queue.record("connector:fixture", segment, SystemTime::now(), None);
    let start = queue.next(None);
    assert!(queue.take_next(None, "end")["pending"].is_null());
    queue
        .0
        .lock()
        .unwrap()
        .push_front(json!({"id":"detail","event":{"kind":"file"}}));
    assert_eq!(queue.take_next(None, "lifecycle"), start);
    queue.record(
        "connector:fixture",
        segment,
        SystemTime::now(),
        Some("closed"),
    );
    let end = queue.take_next(None, "end");
    assert_eq!(end["pending"]["event"]["kind"], "end");
    assert_eq!(queue.take_next(Some("wrong"), "end"), end);
    assert_eq!(queue.next(end["pending"]["id"].as_str()), start);
    assert!(queue.take_next(start["pending"]["id"].as_str(), "lifecycle")["pending"].is_null());
    assert_eq!(queue.next(None)["pending"]["id"], "detail");
}
