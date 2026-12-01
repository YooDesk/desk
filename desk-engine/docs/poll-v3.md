# SDK poll v3

`yd_engine_poll_v3` is an additive internal C ABI. The original `Frame`,
`yd_engine_poll` and `yd_engine_poll_v2` remain unchanged. The header is
[`yoodesk_engine_v3.h`](../include/yoodesk_engine_v3.h). This is not a network
protocol extension or permission to enable the reference encoder candidate.

The caller owns both output buffers. A successful call copies one frame and its
matching codec/PTS/reference record under the same queue lock, then marks that
frame fetched. Empty, closed, invalid-pointer and insufficient-capacity results
do not consume a frame or modify output storage. Memory validity and separation
remain the caller's responsibility, as with the existing poll functions.

`reference_flags=0` means unknown: keep reliable delivery. Bit 0 means known;
bit 1 means disposable and requires bit 0 and a non-keyframe. Other bits and
`reserved` are zero. `required_predecessor_pts=-1` denotes unknown or a known
keyframe; a known non-keyframe names an earlier output PTS in the same viewer.
Unknown evidence never becomes disposable. Consumers must reject unsupported
flag combinations and must not treat this ABI as an LTR capability.

The structure uses native C alignment and integer widths for the target. On
64-bit targets its size is 40 bytes, with PTS at offset 16, flags at 24 and
predecessor at 32. No Rust object, allocator, reference or owned pointer crosses
the ABI. A future layout change requires a new versioned function and header.

The private [worker IPC contract](../../docs/worker-video-poll-v3.md) now supports
generation-scoped negotiation and strict v3 reads. The Host now implements the
[source reference policy](../../docs/host-source-reference-policy.md); producer
scheduling and full runtime acceptance remain separate work. Old consumers use
the existing calls.
