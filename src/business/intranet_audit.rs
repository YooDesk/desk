use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::VecDeque;
use std::sync::Mutex;
use std::time::SystemTime;

#[derive(Default)]
pub(crate) struct AuditQueue(Mutex<VecDeque<Value>>);

impl AuditQueue {
    pub fn record(&self, principal: &str, segment: uuid::Uuid, at: SystemTime, reason: Option<&str>) {
        let Some(remote) = principal.strip_prefix("connector:") else {
            return;
        };
        let timestamp = at
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;
        let mut pending = self.0.lock().unwrap_or_else(|err| err.into_inner());
        if pending.len() >= 4096 {
            tracing::warn!("desktop audit queue full");
            return;
        }
        let kind = if reason.is_some() { "end" } else { "start" };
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
        pending.push_back(json!({
            "id": uuid::Uuid::new_v4(),
            "event": {
                "authorization_hash": URL_SAFE_NO_PAD.encode(Sha256::digest(remote.as_bytes())),
                "segment_id": segment.simple().to_string(), "timestamp_ms": timestamp,
                "kind": kind, "reason": reason
            }
        }));
    }

    pub fn next(&self, ack: Option<&str>) -> Value {
        let mut pending = self.0.lock().unwrap_or_else(|err| err.into_inner());
        if let Some(id) = ack {
            if pending.front().is_some_and(|row| row["id"] == id) {
                pending.pop_front();
            }
        }
        json!({"pending": pending.front()})
    }
}
