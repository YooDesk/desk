# Private worker video poll v3

The existing authenticated worker framing, `v:1` hello/ready exchange, owner
checks and deadlines remain unchanged. This is private IPC, not a public Desk
capability or network protocol extension.

The existing read-only `capabilities` response may add
`"_worker_protocol":{"v":1,"features":["video.poll.v3"]}`. Old typed capability
readers ignore this private member. Absence selects `poll_v2`; no speculative
new command is sent. Version 1 allows only `v` and `features`, at most 16 unique
ASCII identifiers of 1..64 letters/digits/dot/underscore/hyphen. Unknown features
are ignored. Unknown positive versions select the old poll; malformed version 1
invalidates that worker generation. Declarations and pending replies never carry
across worker replacement.

`poll_v3` accepts exactly `{"conn":positive_i32}`. It uses the existing media
poll quota and returns only `{"present":false}` with no bytes when empty. A
present reply has exactly `present,key,pts,codec,reference_flags,reference_reserved,
required_predecessor_pts`, plus 1..8MiB binary payload. Key is boolean, timestamps
are signed i64, codec is an existing SDK tag, flags/reserved are u32. Reserved
is zero. Flag/sentinel rules match SDK poll v3. Unknown references remain reliable.

Malformed v3 replies invalidate only the matching worker generation. Malformed
data, failed commands or replacement do not trigger `poll_v2` retry:
the frame may already have been consumed. New poll support is not an encoder
reference, disposable-frame, LTR or permission capability. Producer scheduling
and Host ledger integration require separate validation.
