use super::{rpc::Reply, video_reply_error, checked_video_packet, VideoPacket};
use crate::{desk::DeskCapabilities, json::ApiError};
use serde_json::{json, Value};

pub const KNOWN: u32 = 1;
pub const DISPOSABLE: u32 = 2;
pub const FEATURE: &str = "video.poll.v3";

pub(crate) use crate::desk::video_reference::VideoReference;

pub(super) fn capability_value(caps: DeskCapabilities) -> Value {
    let mut value=serde_json::to_value(caps).expect("DeskCapabilities is serializable");
    value["_worker_protocol"]=json!({"v":1,"features":[FEATURE, super::video_policy::FEATURE]});
    value
}

pub(super) fn features(value: &Value) -> Result<std::collections::HashSet<&str>, ApiError> {
    let object=value.as_object().ok_or_else(video_reply_error)?;
    let Some(declaration)=object.get("_worker_protocol") else {return Ok(Default::default());};
    let declaration=declaration.as_object().ok_or_else(video_reply_error)?;
    let version=declaration.get("v").and_then(Value::as_u64).filter(|v|*v>0).ok_or_else(video_reply_error)?;
    if version!=1 {return Ok(Default::default());}
    if declaration.len()!=2 {return Err(video_reply_error());}
    let features=declaration.get("features").and_then(Value::as_array).filter(|items|items.len()<=16).ok_or_else(video_reply_error)?;
    let mut seen=std::collections::HashSet::new();
    for item in features {
        let item=item.as_str().filter(|item|!item.is_empty()&&item.len()<=64&&
            item.bytes().all(|byte|byte.is_ascii_alphanumeric()||b"._-".contains(&byte))).ok_or_else(video_reply_error)?;
        if !seen.insert(item) {return Err(video_reply_error());}
    }
    Ok(seen)
}

pub(super) fn checked_reference(flags:u32,reserved:u32,parent:i64,key:bool,pts:i64)
    -> Result<Option<VideoReference>,ApiError>
{
    if reserved!=0||flags&!(KNOWN|DISPOSABLE)!=0 {return Err(video_reply_error());}
    if flags==0 {return if parent == -1 {Ok(None)}else{Err(video_reply_error())};}
    if flags&KNOWN==0||pts<0 {return Err(video_reply_error());}
    let disposable=flags&DISPOSABLE!=0;
    if key {
        if disposable||parent != -1 {return Err(video_reply_error());}
    }else if parent<0||parent>=pts {return Err(video_reply_error());}
    Ok(Some(VideoReference {disposable,required_predecessor_pts:(!key).then_some(parent)}))
}

pub(super) const MAX_FRAME_BYTES: usize = 8 << 20;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum PollVersion { V2, V3 }

impl PollVersion {
    pub(super) fn decode(self, reply: Reply) -> Result<Option<VideoPacket>, ApiError> {
        let fields = reply.value.as_object().ok_or_else(video_reply_error)?;
        let present = reply.value["present"].as_bool().ok_or_else(video_reply_error)?;
        if self == Self::V3 && (fields.len() != if present { 7 } else { 1 } || reply.bytes.len() > MAX_FRAME_BYTES) {
            return Err(video_reply_error());
        }
        if !present {
            return reply.bytes.is_empty().then_some(None).ok_or_else(video_reply_error);
        }
        let number = |name: &str| reply.value[name].as_u64()
            .and_then(|value| u32::try_from(value).ok()).ok_or_else(video_reply_error);
        let key = reply.value["key"].as_bool().ok_or_else(video_reply_error)?;
        let pts = reply.value["pts"].as_i64().ok_or_else(video_reply_error)?;
        let mut packet = checked_video_packet(reply.bytes, key, pts, number("codec")?)?;
        if self == Self::V3 {
            let parent = reply.value["required_predecessor_pts"].as_i64().ok_or_else(video_reply_error)?;
            packet.reference = checked_reference(number("reference_flags")?, number("reference_reserved")?, parent, key, pts)?;
        }
        Ok(Some(packet))
    }

    pub(super) fn encode(self, packet: Option<VideoPacket>) -> Reply {
        let Some(packet) = packet else {
            return Reply { value: json!({"present":false}), bytes: Vec::new() };
        };
        let mut value = json!({"present":true,"key":packet.key,"pts":packet.pts,"codec":packet.codec as u32});
        if self == Self::V3 {
            let flags = packet.reference.map_or(0, |info| KNOWN | if info.disposable { DISPOSABLE } else { 0 });
            value["reference_flags"] = json!(flags);
            value["reference_reserved"] = json!(0);
            value["required_predecessor_pts"] = json!(packet.reference.and_then(|info| info.required_predecessor_pts).unwrap_or(-1));
        }
        Reply { value, bytes: packet.data }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn supports_v3(value: &Value) -> Result<bool, ApiError> {
        Ok(features(value)?.contains(FEATURE))
    }

    fn present()->Reply {Reply {value:json!({"present":true,"key":false,"pts":100,"codec":3,
        "reference_flags":3,"reference_reserved":0,"required_predecessor_pts":70}),bytes:vec![1,2,3]}}

    #[test]
    fn private_declaration_preserves_legacy_typed_capabilities() {
        let caps=DeskCapabilities::none();let value=capability_value(caps.clone());
        assert_eq!(serde_json::from_value::<DeskCapabilities>(value.clone()).unwrap(),caps);
        assert!(supports_v3(&value).unwrap());
        assert!(!supports_v3(&serde_json::to_value(caps).unwrap()).unwrap());
        assert!(!supports_v3(&json!({"_worker_protocol":{"v":2}})).unwrap());
        assert!(!supports_v3(&json!({"_worker_protocol":{"v":1,"features":["unknown.future"]}})).unwrap());
    }

    #[test]
    fn malformed_declarations_do_not_enable_new_commands() {
        let too_many=(0..17).map(|index|format!("feature{index}")).collect::<Vec<_>>();
        for declaration in [Value::Null,json!({"v":0,"features":[]}),json!({"v":true,"features":[]}),
            json!({"v":1,"features":[FEATURE,FEATURE]}),json!({"v":1,"features":[1]}),
            json!({"v":1,"features":[" "]}),json!({"v":1,"features":[],"extra":true}),
            json!({"v":1,"features":["a".repeat(65)]}),json!({"v":1,"features":too_many})] {
            assert!(supports_v3(&json!({"_worker_protocol":declaration})).is_err());
        }
    }

    #[test]
    fn known_and_unknown_references_round_trip_without_wire_inference() {
        for (key,reference) in [(false,None),(true,None),
            (true,Some(VideoReference {disposable:false,required_predecessor_pts:None})),
            (false,Some(VideoReference {disposable:true,required_predecessor_pts:Some(70)})),
            (false,Some(VideoReference {disposable:false,required_predecessor_pts:Some(70)}))] {
            let mut packet=checked_video_packet(vec![1,2,3],key,100,3).unwrap();packet.reference=reference;
            let decoded=PollVersion::V3.decode(PollVersion::V3.encode(Some(packet))).unwrap().unwrap();
            assert_eq!(decoded.reference,reference);assert_eq!(decoded.data,vec![1,2,3]);assert_eq!(decoded.key,key);
        }
    }

    #[test]
    fn v3_rejects_unknown_fields_bad_flags_and_noncanonical_numbers() {
        for (name,value) in [("codec",json!(0)),("codec",json!(u64::MAX)),("key",json!(1)),
            ("pts",json!(-1)),("pts",json!(u64::MAX)),("reference_flags",json!(2)),
            ("reference_flags",json!(4)),("reference_flags",json!(-1)),("reference_flags",json!(u64::MAX)),
            ("reference_reserved",json!(1)),("required_predecessor_pts",json!(100)),
            ("required_predecessor_pts",json!(-1)),("key",json!(true)),("extra",json!(0))] {
            let mut reply=present();reply.value[name]=value;assert!(PollVersion::V3.decode(reply).is_err(),"{name}");
        }
        let mut reply=present();reply.value.as_object_mut().unwrap().remove("codec");assert!(PollVersion::V3.decode(reply).is_err());
        let mut reply=present();reply.bytes=vec![0; (8<<20)+1];assert!(PollVersion::V3.decode(reply).is_err());
        let mut reply=present();reply.value["reference_flags"]=json!(0);assert!(PollVersion::V3.decode(reply).is_err());
    }

    #[test]
    fn legacy_poll_neither_exposes_nor_trusts_reference_metadata() {
        let packet = PollVersion::V3.decode(present()).unwrap();
        let reply = PollVersion::V2.encode(packet);
        assert_eq!(reply.value, json!({"present":true,"codec":3,"key":false,"pts":100}));
        assert_eq!(reply.bytes, [1, 2, 3]);
        assert!(PollVersion::V3.decode(reply).is_err());
        assert!(PollVersion::V2.decode(present()).unwrap().unwrap().reference.is_none());
        assert!(PollVersion::V2.decode(PollVersion::V2.encode(None)).unwrap().is_none());
    }

    #[test]
    fn empty_reply_is_exact_and_never_carries_payload_or_references() {
        assert!(PollVersion::V3.decode(PollVersion::V3.encode(None)).unwrap().is_none());
        for value in [json!({}),json!({"present":false,"codec":3}),json!({"present":0})] {
            assert!(PollVersion::V3.decode(Reply {value,bytes:Vec::new()}).is_err());
        }
        assert!(PollVersion::V3.decode(Reply {value:json!({"present":false}),bytes:vec![1]}).is_err());
    }

    #[test]
    #[cfg(target_pointer_width="64")]
    fn raw_v3_binding_matches_sdk_c_layout() {
        use super::super::RawFrameV3;
        assert_eq!(std::mem::size_of::<RawFrameV3>(),40);
        assert_eq!(std::mem::offset_of!(RawFrameV3,pts),16);
        assert_eq!(std::mem::offset_of!(RawFrameV3,reference_flags),24);
        assert_eq!(std::mem::offset_of!(RawFrameV3,required_predecessor_pts),32);
    }
}
