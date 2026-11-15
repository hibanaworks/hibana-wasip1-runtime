# WASI / ChoreoFS boundary

Follow the parent Hibana development principles. The filesystem object presented
to a guest must own or borrow its actual Endpoint before an operation on it is
processed. Path, fd, offset, bytes and codec data are not choreography authority.

Never return a generic closed request file to application code for path/phase
dispatch into another business protocol. Never expose a raw pending call plus
a freely constructible successful completion. Do not restore that path as a
compatibility mode, callback, public trait implementation or testing feature.

The normal safe path must bind guest, file and actual Endpoint until its real
request/reply completes. Keep the exact binding across cancellation; do not
accept a reply from another fd, run or request occurrence. Only actual Endpoint
ownership may be returned, and only at the corresponding completed boundary.
Business receive/effect/reply steps remain visible in their localsides. Generic
Wasm ABI and file routing belong here and must not encode task phases.

ChoreoFS presents the choreography's projected operations to an autonomous
shell. It is not a host workflow that chooses the shell's next operation.
A pre-admission Endpoint refusal must return a failed WASI call while retaining
the same guest, bindings and protocol continuation for another legal attempt.
Do not terminate the guest for that refusal, fabricate a successful reply or
advance the choreography. Accepted-I/O and ownership-transfer failures remain
terminal; a retry must never reissue an already accepted request.

Do not turn an application's blocked loan schedule into a new host workflow
adapter or another file policy. An agent's actual operation must determine its
request; an advance grant must not choose that agent's reconsideration or
finalization branch. Check wash's real capabilities before attributing such a
failure to the shell. New ownership bindings need actual Wasm tests with both
legal choices and cancellation, rather than only a buildable projected source.

Keep no_std, no heap allocation and caller-owned placement. Verify the public
boundary with real Wasm/Endpoint executions and compile-fail cases; check new
library memory/placement boundaries with Miri. Safe ChoreoFix applications are
not Miri targets. Do not report source inspection or an old application's pass
as qualification of the new bound-file path.
