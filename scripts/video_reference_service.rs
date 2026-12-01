// Static-crate sidecar only. No protobuf field, wire feature or C ABI change.
static YOODESK_VIDEO_REFERENCES: std::sync::OnceLock<std::sync::Mutex<
    yoodesk_reference_messages::ReferenceMessages<Message, scrap::codec::EncodedReferenceMetadata>
>> = std::sync::OnceLock::new();

pub fn yoodesk_video_reference_message(message: Message, encoder: &Encoder) -> Arc<Message> {
    let values = match &message.union {
        Some(base::message_proto::message::Union::VideoFrame(video)) => match &video.union {
            Some(base::message_proto::video_frame::Union::Av1s(frames)) if frames.frames.len() == 1 => {
                let frame = &frames.frames[0];
                encoder.codec.output_reference(frame.pts).filter(|info| {
                    frame.pts >= 0 && !frame.data.is_empty() && info.key == frame.key &&
                    !(info.key && info.disposable) &&
                    if info.key { info.required_predecessor_pts.is_none() } else {
                        info.required_predecessor_pts.is_some_and(|parent| parent >= 0 && parent < frame.pts)
                    }
                }).map(|info| vec![(frame.pts, info)]).unwrap_or_default()
            }
            _ => Vec::new(),
        },
        _ => Vec::new(),
    };
    let message = Arc::new(message);
    if !values.is_empty() {
        if let Ok(mut registry) = YOODESK_VIDEO_REFERENCES.get_or_init(||
            std::sync::Mutex::new(yoodesk_reference_messages::ReferenceMessages::new(256))).lock() {
            registry.publish(&message, values);
        }
    }
    message
}

pub fn yoodesk_video_reference_metadata(message: &Arc<Message>, pts: i64)
    -> Option<scrap::codec::EncodedReferenceMetadata>
{
    YOODESK_VIDEO_REFERENCES.get()?.lock().ok()?.lookup(message, pts)
}

// Private service policy. Missing is false; no environment/OS-specific flow and
// no client/network/C ABI field enables this pending runtime/cost acceptance.
pub const YOODESK_REFERENCE_CONTROL_OPTION: &str = "yoodesk-controlled-reference";

pub struct YoodeskReferenceEncoder {
    encoder: Encoder,
    schedule: yoodesk_reference_schedule::Schedule,
}

impl YoodeskReferenceEncoder {
    pub fn new(mut encoder: Encoder, requested: bool) -> hbb_common::ResultType<Self> {
        let schedule = yoodesk_reference_schedule::Schedule::configure(requested,
            || encoder.codec.configure_non_reference())?;
        Ok(Self { encoder, schedule })
    }

    pub fn encode_to_message(&mut self, frame: scrap::EncodeInput, pts: i64)
        -> hbb_common::ResultType<base::message_proto::VideoFrame>
    {
        self.schedule.prepare(|| self.encoder.codec.request_non_reference())?;
        let output = self.encoder.encode_to_message(frame, pts)?;
        self.schedule.accepted();
        Ok(output)
    }
}

impl std::ops::Deref for YoodeskReferenceEncoder {
    type Target = Encoder;
    fn deref(&self) -> &Encoder { &self.encoder }
}

impl std::ops::DerefMut for YoodeskReferenceEncoder {
    fn deref_mut(&mut self) -> &mut Encoder { &mut self.encoder }
}

// Static refinement receives a generic input encoder so coercion to &mut
// Encoder cannot silently bypass the shared cadence. Existing callers/tests
// with a plain Encoder keep their original behavior.
pub trait YoodeskSharedInput {
    fn as_encoder(&self) -> &Encoder;
    fn encode_input(&mut self, frame: scrap::EncodeInput, pts: i64)
        -> hbb_common::ResultType<base::message_proto::VideoFrame>;
}
impl YoodeskSharedInput for Encoder {
    fn as_encoder(&self) -> &Encoder { self }
    fn encode_input(&mut self, frame: scrap::EncodeInput, pts: i64)
        -> hbb_common::ResultType<base::message_proto::VideoFrame>
    { self.codec.encode_to_message(frame, pts) }
}
impl YoodeskSharedInput for YoodeskReferenceEncoder {
    fn as_encoder(&self) -> &Encoder { &self.encoder }
    fn encode_input(&mut self, frame: scrap::EncodeInput, pts: i64)
        -> hbb_common::ResultType<base::message_proto::VideoFrame>
    { self.encode_to_message(frame, pts) }
}
