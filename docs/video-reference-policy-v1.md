# Shared reference policy v1 contract

Status: SDK setter/shared-service binding and private worker policy command/feature negotiation implemented. Generation-bound configure-plus-subscribe is implemented in the private EngineBackend path; Host/operator opt-in configuration is wired; runtime and cost acceptance remain pending. The private worker feature is present in source; candidate builds must be bound to acceptance evidence. Existing production behavior remains default-off. This extends the shared scheduling core described in host-source-reference-policy.md and does not change media-lane-v2.

## Ownership and configuration

One operator-owned policy applies to all displays and viewers in an engine process. Browser/session options cannot enable it. Configuration is immutable while any viewer is subscribed; configuration and subscribe must serialize under the existing SDK lifecycle lock. No per-OS or environment activation path is permitted.

Mode 0 is conservative/default. Mode 1 requests the existing controlled non-reference cadence, every third accepted input. The cadence is not configurable in v1. Missing configuration means mode 0. Unknown versions, modes, nonzero reserved fields or unknown JSON fields fail validation before any subscription or shared QoS mutation. Repeating the same configuration is idempotent; changing it with active viewers fails without disrupting them. Removing the last viewer does not implicitly change policy; worker replacement resets policy to default and requires explicit reconfiguration.

Unsupported codec configuration retains conservative encoding and unknown reference metadata, as the current wrapper does. A mode-1 request is a scheduling policy, not proof of codec capability or disposable output. Actual output classification, exact-message identity, per-viewer PTS mapping, decoded-key qualification and existing discard validation remain authoritative. Codec changes and capture rebuilds must reapply the immutable requested policy before the new encoder's first input.

The operator JSON field is `"video_reference_policy_v1": 1` (integer 0 or 1 only).
Missing/0 is conservative and omitted when serialized, preserving old strict
plugin startup. Host sends the nondefault field only to the Desk plugin, not to
other independently versioned plugins. Desk copies it through BusinessHub into
EncoderSettings; an enabled setting uses the combined policy/subscribe entry.
A build without the native Desk engine rejects enabled startup. There is no
browser/session or environment activation switch. Old Desk plugins reject the
unknown enabled field rather than silently downgrade.

## SDK boundary

Add a separately versioned C function, without changing existing subscribe/poll signatures:

```c
int32_t yd_engine_video_policy_v1(uint32_t version, uint32_t mode,
                                  uint32_t reserved);
```

Version must equal 1; reserved must equal 0. Return 0 on success, -1 on invalid argument, -2 on a conflicting active subscription. The operation configures process policy only; it does not initialize desktop capture, subscribe a viewer, alter frame ownership or promise that a codec supports controlled references. Use fixed-width integers and no Rust objects across the boundary.

Subscribe applies the selected process policy to the shared service before on_subscribe can start capture. The old subscribe APIs remain valid and inherit this process policy; default-off callers keep their current behavior. Validation and failed subscribe must not leak policy or QoS mutations into an existing stream. Native error handling must not retry a potentially committed operation.

## Worker boundary

Introduce a distinct private feature `video.reference-policy.v1` in the existing version-1 _worker_protocol declaration. `video.poll.v3` alone is insufficient. A parent must also have negotiated poll v3 before requesting mode 1 so reference metadata is not silently lost at IPC. No public network capability is added.

Only a matching authenticated generation may receive `video_policy_v1`, with exactly:

```json
{"version":1,"mode":1,"reserved":0}
```

No binary payload is allowed. The success reply is exactly `{}` with no binary bytes. Validate integer ranges and reject booleans, floats, strings, missing/extra fields and unknown versions/modes. This command uses the existing control quota, owner checks and deadlines and must be available in normal and login-window dispatch under the same restrictions as subscribe. It grants no capture or input permission by itself.

Absent feature with default mode: continue the old path and send no speculative new command. Absent feature with explicitly requested mode 1: report unavailable before subscribe; do not silently downgrade the requested policy. A valid business rejection leaves the worker usable. Malformed replies invalidate only the matching generation. Replacement clears capability and configured-policy state; stale declarations or successful replies cannot configure the new worker. A failed or replaced command must not retry against old commands or fall back to capture in the service parent. The private EngineBackend combined subscription path now serializes policy preparation and subscribe and pins both worker requests to one generation. Replacement during either request or between requests fails without replay, connection registration in the new generation, or parent fallback. Native policy preparation and subscribe share a parent transaction lock as well as the SDK lifecycle validation. Host settings must use this combined path rather than call the setter and legacy subscribe independently.

## Required implementation and acceptance

1. Strict shared policy parser/state tests: defaults, all invalid values, same-mode idempotency, active-viewer conflict, last-viewer removal, rebuild and replacement. Concurrency tests must exercise the lock shared with subscribe rather than a separate mock counter.
2. C and C++ declaration compilation, fixed-width signature/symbol validation; existing ABI layouts and old calls unchanged.
3. Worker old/new capability matrix and generation-race tests, including absence of poll v3, malformed responses, owner checks, login-window dispatch, quotas and no retry/fallback.
4. Wire real operator configuration through the Host/Desk plugin and worker bootstrap, never through browser options. Define that config contract before wiring it; the legacy standalone desk/src/config.rs is not proof of the dynamic plugin runtime path.
5. Rebuild SDK and plugin, run relevant SDK/plugin and host dynamic_plugins checks. Preserve source and component hashes.
6. Real default-off legacy H264/wire1 and AV1/wire2 smoke; real configured AV1 flow must produce verified disposable metadata and network discard while retained pictures decode correctly. Forged/required-frame discard remains rejected.
7. Compare quality, bytes, encode cost and throughput under matched conditions before accepting activation. Repeat original healthy 144FPS, physical 0/5% input plus bidirectional 64MiB overlap and weak-network stability gates. Synthetic 128x128 output cannot satisfy these gates. Preserve the remaining P1-P6 matrix, including LTR and actual worker/platform coverage.

Matched-condition diagnostic checkpoint (2026-11-30): the explicit synthetic
test now observes upstream codec_thread_num at AOM construction instead of
treating a later recommendation as actual configuration. Five 2560x1440
40-frame runs (32 measured) all passed encode/decode/reference checks. The
shared-policy q2/q2.5 samples used16 threads like the default q2 baseline, but
had about9.89% more bytes and0.159dB lower weighted420 reconstruction PSNR.
Neither meets the predeclared0.05dB objective-match tolerance. q2.25 actually
used8 threads and is excluded from cost ratios. Default before/after pixels and
bytes match exactly; mean encode time drifted13.4%, so short timing does not
establish a policy performance effect. Upstream quantizer bounds saturate at
ratio2; additional target bitrate produced identical q2/q2.5 candidate outputs
in this source. No subjective equal-quality, desktop throughput or activation
acceptance follows. Reports and binary/source hashes:
artifacts/av1-reference-matched-quality-summary.json. Production code/defaults
and existing DLL remain unchanged; only an ignored synthetic test was extended.

Implementation locations verified: desk-engine/src/lib.rs and video_bridge.rs (SDK/lifecycle), src/desk/engine/{mod,rpc,worker,video_poll}.rs (native/IPC), scripts/video_reference_service.rs and patch_video_reference_messages.py (shared encoder). Confirmed runtime ownership: webservice/src/plugins.rs serializes Host Config in the plugin start request; common/rust/plugin_runtime.rs decodes the plugin Config and desk/src/desktop_runtime.rs passes it to BusinessHub::with_config for native Desk and Android. That copies encoder settings into DeskSessionManager, whose spawn_capture invokes EngineBackend subscribe. Both Host and Desk strict config types therefore need a compatible operator policy field; absent/default serialization must remain compatible with old plugins.
