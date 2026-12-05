# Host source reference policy

This implements the existing [media v2](../frontend/protocol/media-lane-v2.md) proved
disposable class. No network field, flag or client-supplied reference is added.
The reference encoder candidate remains disabled pending runtime/cost acceptance.

Native/worker packets carry optional validated references. After serialization,
each business session binds them to the exact broadcast frame object and PTS in
a lazy, bounded weak sidecar. Equal bytes/PTS, a different object or another
business session cannot borrow that evidence. Missing/poisoned/evicted evidence
does not authorize SDK-based discard. Existing proved H264 NAL classification
remains the legacy fallback; its boolean cannot enable AV1/HEVC discard.

Each authenticated media stream tracks a codec reference anchor separately from
the conservative wire required chain. A known key starts the source anchor.
Known deltas must name that anchor; proved disposable deltas do not advance it.
Unknown admitted metadata clears eligibility until another known key. Invalid
known parents fail admission without advancing IDs or source state. Refresh
clears eligibility; an unowned/cached picture cannot commit a replacement anchor.

The wire continues naming its latest required message, including disposable
codec pictures conservatively promoted during bootstrap. SDK parent PTS are
never copied into wire message IDs. Real decoded-key evidence is still required
before a proved disposable picture can receive flag 0. Admission commits source
state only after the existing SDK ownership/ledger checks succeed.

Drop receipts still contain only host-issued message IDs. They cannot release a
promoted required picture, advance decoder ACK counts or forge an SDK timing
sample. Codec/sidecar/vector tests do not substitute for actual configured
encoding, network loss, decoder, resource and physical input/FPS acceptance.

## Shared input scheduling (default disabled)

The common capture service now owns one `YoodeskReferenceEncoder` per shared
encoder. Its bounded cadence requests a non-reference input every third
successfully accepted input only after the codec accepts explicit configuration
before its first input. Errors do not advance the cadence or consume a prepared
hint. Buffered successful input advances it; keyframe precedence and actual
output metadata remain the codec's responsibility. Unsupported capability stops
hints and retains conservative transport classification.

Capture, buffered retries and static refinement use the same input interface.
Static refinement must not coerce the wrapper to a plain encoder and bypass its
cadence; its publication also uses the exact-message sidecar. Encoder quality,
shared QoS, worker/FFI layouts and network descriptions remain unchanged.

The private service option `yoodesk-controlled-reference` is absent/false by
default. Operator configuration `video_reference_policy_v1: 1` now reaches the
shared service through a versioned SDK setter and negotiated worker command;
configuration and subscribe bind to one worker generation. Default serialization
omits the field, and Host sends enabled configuration only to Desk. See
[the policy contract](video-reference-policy-v1.md). No public viewer option or
environment override activates it. Opt-in wiring is not acceptance of cost,
quality, resource, physical throughput or actual network discard behavior.


## Late discard settlement after an SDK reset

Each exact Host ledger entry remembers whether its disposable class was qualified
by genuine decoding of that epoch. An SDK reset can retire its fetched credit
before its already-enqueued receipt arrives. Clearing current decoder readiness
must not erase that historical qualification. Current epoch equality, exact
issued identity, disposable classification and one-use settlement remain required.

The SDK atomically validates the whole batch against current fetched ownership
or its bounded one-use reset-retired fetched proofs. Current pictures still
require real decoder startup. A retired-only settlement consumes proof and
releases zero bytes, never notifies new fetch credit, never updates decode/QoS
metrics, and never unlocks the replacement decoder bootstrap. Unknown, evicted,
unfetched, duplicate or mixed invalid batches fail without mutation. The Host
removes settled message mappings, so a replay cannot reuse a reset proof.

No wire fields or C layouts change. Existing strict discard primitives remain
available; the authenticated Host bridge uses the proof-aware settlement path.
This does not authorize old epochs, required frames or arbitrary client PTS.

## Decoded ACK after SDK retired-proof eviction

The bounded Host ledger already stores exact issued/fetched identities and can
retire their SDK ownership when a new key is admitted. A late decoded ACK can
arrive before that sweep while automatic SDK resets have evicted their shorter
retired history. The Host now applies the same ownership rule to this ordering:
only after exact pending membership validation, if SDK ACK fails and a successful
ownership query says the credit is no longer fetched, consume that single Host
proof as a retired ACK. The existing SDK strict APIs remain unchanged.

This path releases no SDK bytes or source fetch notification, produces no
decoded/latency/QoS sample, and cannot unlock a new decoder bootstrap. Active
ownership and unavailable/malformed ownership replies keep the original failure.
Unknown or replayed IDs never reach either SDK callback. Connection/worker
generation and active-session checks remain authoritative. No proof limit,
deadline, wire message or ABI changes. This repairs the proven SDK-eviction
ordering only; reliable delivery stalls and reset-fence timeouts remain separate
acceptance requirements.
