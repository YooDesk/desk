#ifndef YOODESK_ENGINE_V3_H
#define YOODESK_ENGINE_V3_H
#include <stddef.h>
#include <stdint.h>

#define YD_ENGINE_REFERENCE_KNOWN UINT32_C(1)
#define YD_ENGINE_REFERENCE_DISPOSABLE UINT32_C(2)

/* Native C layout for the caller's target architecture; never a wire record.
 * Old Frame/poll/poll_v2 layouts are unchanged. No owned pointers are returned. */
typedef struct YdEngineFrameV3 {
    size_t len;
    int32_t key;
    uint32_t codec; /* 1 H264, 2 HEVC, 3 AV1, 4 VP8, 5 VP9 */
    int64_t pts;
    uint32_t reference_flags;
    uint32_t reserved; /* Always zero. */
    int64_t required_predecessor_pts; /* -1 for unknown or known keyframe. */
} YdEngineFrameV3;

#ifdef _WIN32
#define YD_ENGINE_V3_CALL __cdecl
#else
#define YD_ENGINE_V3_CALL
#endif
#ifdef __cplusplus
extern "C" {
#endif
/* Process-wide policy, not a codec capability or permission grant.
 * version=1, mode=0 (default conservative) or 1 (controlled references), reserved=0.
 * 0 success; -1 invalid fields; -2 policy change conflicts with active viewers.
 * Same-mode calls are idempotent; last-viewer removal preserves policy.
 * Does not initialize capture. Call before subscribe. Old APIs are unchanged. */
int32_t YD_ENGINE_V3_CALL yd_engine_video_policy_v1(uint32_t version,
    uint32_t mode, uint32_t reserved);

/* 0 success, 1 empty, -1 invalid argument/capacity, -2 unavailable.
 * Only success writes data/frame and consumes one queued frame atomically.
 * Caller provides valid, writable, non-overlapping data and frame storage.
 * KNOWN=0 means reliable/unknown; DISPOSABLE is valid only with KNOWN and !key.
 * Known deltas name an earlier PTS in this connection, never a source PTS.
 * A known key has no predecessor. Replayed frames retain their original PTS. */
int32_t YD_ENGINE_V3_CALL yd_engine_poll_v3(int32_t conn, uint8_t *data,
    size_t cap, YdEngineFrameV3 *frame, uint64_t timeout_ms);
#ifdef __cplusplus
}
#endif
#endif
