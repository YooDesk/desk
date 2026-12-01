# Shared video codec negotiation (candidate)

Desk uses the existing `SessionCreate.options.video_codecs` field. Omission
preserves the H.264-only contract. An explicit list contains one to three unique
format identifiers: `h264`, `hevc`, `av1`. Its first element is the viewer's
preference. These identifiers describe formats, not RFC codec profile strings.
Empty lists, null, duplicate or unknown identifiers are rejected. The generic
business schema remains unchanged; this is Desk's supported runtime subset.

The native engine selects one encoder for the intersection of all admitted
viewers' decoder capabilities and available encoders. A legacy viewer contributes
H.264 only. An incompatible subscription fails without changing admitted viewers.
Viewers without H.264 cannot use the software-only backend. Leaving a session
removes its capability constraint using the existing native unsubscribe path.

Media V1 retains its H.264 dependency and expiry rules. A session with an explicit
multi-format or non-H.264 contract cannot open Media V1; it receives HTTP 409.
Media V2 and the reliable business video stream retain actual protobuf format
fields. Reliable fallback uses the existing business session and fresh stream
ticket. No public plugin ABI, frozen V1 asset, or protobuf layout changes.

The browser discovers capabilities only for the explicit `dependency2` profile,
with a two-second bound. Other profiles and unavailable discovery keep legacy
behavior. Queries advertise only supported formats; actual sequence headers
still configure the decoder. A support query is not proof of successful decoding.
An actual decoder failure can select software decoding for that codec and session.
Successful decoder output clears its consecutive failure count. If software
decoding also fails without output and another advertised format remains, the
browser removes the failed format for that business session.

Native hosts advertise `desk.video.codecs.reduce` in `supported_features`.
Only after this advertisement may a client POST to the existing owned session
`endpoint/` with `{"action":"video.codecs","video_codecs":["h264"]}`.
The host checks CSRF, ownership, expiry and `screen.view`. This is allowed for
read-only viewers. The list must be a strict subset of the current declaration,
or exactly the same ordered list for an idempotent no-op. Expanding, merely
reordering, emptying, or changing a legacy declaration is rejected. Native
selection succeeds before the session commits the reduced list. An incompatible
update preserves the other viewers and the old admitted capabilities.

This extends the candidate endpoint V2 schema; frozen V1 assets are unchanged.
Older hosts do not advertise the feature, so new clients do not send the action.
Late HTTP completion cannot change a replacement business session. Transitional
failed-format packets are ignored without fabricating decoded acknowledgments;
the shared encoder supplies a new keyframe for the remaining common format.

Runtime positive and negative cases are in
`protocol/vectors-v2/desk-video-codecs.json` and are executed by Rust tests.
The browser probe regression covers support, rejection, legacy behavior and timeout.
The headless acceptance run `runtime-20261129T074829247820Z` verified actual
AV1 -> H.264 -> AV1 when an H.264-only viewer joined and left, with the original
business session preserved. HEVC decoding, bandwidth/quality comparisons and the
full stability matrix remain required.
