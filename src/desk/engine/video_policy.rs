//! Private worker policy contract; never accepts a browser capability as proof.
use crate::json::{ApiError, codes};
use serde_json::{json, Value};
pub const FEATURE: &str = "video.reference-policy.v1";

pub(super) fn parse(value: &Value) -> Result<u32, ApiError> {
    let invalid = || ApiError::new(400, codes::INVALID_REQUEST, "invalid video reference policy");
    let fields = value.as_object().filter(|v| v.len() == 3).ok_or_else(invalid)?;
    if fields.get("version").and_then(Value::as_u64) != Some(1)
        || fields.get("reserved").and_then(Value::as_u64) != Some(0) { return Err(invalid()); }
    fields.get("mode").and_then(Value::as_u64).filter(|v| *v <= 1)
        .map(|v| v as u32).ok_or_else(invalid)
}
pub(super) fn args(mode: u32) -> Value { json!({"version":1,"mode":mode,"reserved":0}) }
pub(super) fn valid_reply(reply: &super::rpc::Reply) -> bool {
    reply.bytes.is_empty() && reply.value.as_object().is_some_and(|v| v.is_empty())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn policy_fields_are_strict_and_never_coerced() {
        for mode in 0..=1 { assert_eq!(parse(&args(mode)).unwrap(), mode); }
        for bad in [Value::Null,json!({}),json!({"version":1,"mode":1}),
            json!({"version":1,"mode":1,"reserved":0,"extra":0}),args(2),
            json!({"version":2,"mode":1,"reserved":0}),
            json!({"version":1,"mode":true,"reserved":0}),
            json!({"version":1,"mode":1.0,"reserved":0}),
            json!({"version":1,"mode":"1","reserved":0}),
            json!({"version":1,"mode":-1,"reserved":0}),
            json!({"version":1,"mode":1,"reserved":1})] { assert!(parse(&bad).is_err(), "{bad}"); }
    }
    #[test]
    fn policy_reply_requires_empty_object_without_binary() {
        let reply = |value,bytes| super::super::rpc::Reply {value,bytes};
        assert!(valid_reply(&reply(json!({}),vec![])));
        for bad in [Value::Null,json!({"ok":true}),json!([])] {
            assert!(!valid_reply(&reply(bad,vec![])));
        }
        assert!(!valid_reply(&reply(json!({}),vec![1])));
    }
}
