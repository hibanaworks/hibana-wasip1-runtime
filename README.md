# hibana-wasip1-runtime

Development checkpoint `progress-20261112` publishes work in progress, not a
release or a complete-gate success. Its path dependency selects the canonical
sibling Hibana checkout; use Hibana's same checkpoint tag to reproduce it.
Ordinary CI runs on branch pushes and pull requests, not progress tags.

`hibana-wasip1-runtime` is a Rust 2024, `#![no_std]`, bounded WASI Preview 1
runtime boundary for Wasm guests that advance under Hibana choreography.

The crate is intentionally narrow. It parses and runs a WASI P1 guest, copies
data across the guest-memory ABI, lowers supported imports into typed Hibana
messages, and resumes the guest only after the matching typed completion is
received.

```text
WASI P1 guest
  -> GuestMemory
  -> HibanaWasiGuest::resume_wasi_boundary(..., BudgetRun)
  -> WasiBoundaryStep
  -> WasiImportRequest / WasiImportCompletion
  -> Hibana Endpoint send::<protocol::*ReqMsg>() / recv::<protocol::*RetMsg>()
```

It depends on `hibana`; it does not define a second message system, a host
policy layer, or a filesystem fallback.

This development checkout uses Hibana `0.10.0` from the canonical sibling
`../hibana`, including its current changes under validation.

## Development dependency

Keep this repository beside the current `hibana` checkout. Applications in the
same workspace select this source directly:

```toml
[dependencies]
hibana-wasip1-runtime = { path = "../hibana-wasip1-runtime" }
```

## What This Crate Is

This crate is for embedding a WASI P1 guest inside a Hibana protocol. The guest
executes until it reaches a visible boundary, and that boundary becomes a typed
protocol event.

The core path is:

1. caller provides a Wasm module, `GuestMemory`, fd bindings, and Hibana
   endpoint;
2. `resume_wasi_boundary(..., BudgetRun)` runs the guest with explicit fuel;
3. the runtime stops at budget exhaustion, a supported WASI import,
   `memory.grow`, or process exit;
4. supported imports become `WasiImportRequest` values that the caller sends
   through typed Hibana endpoint operations;
5. the outside local role answers with the matching `protocol::*RetMsg`;
6. the runtime performs checked writeback and resumes only through the consumed
   pending event.

Authority lives in choreography. The runtime can decode an import and preserve
the ABI contract, but it does not decide which operation is allowed in a given
session.

## Public Surface

There are four public surfaces:

| Surface | Used for | Main names |
| --- | --- | --- |
| Engine stepper | running the guest to a WASI boundary | `HibanaWasiGuestStorage`, `HibanaWasiGuest`, `BudgetRun`, `WasiBoundaryStep`, `WasiImportPending`, `WasiMemoryGrowPending`, `WasiImportRequest`, `WasiImportCompletion` |
| Guest memory | caller-owned WASM linear-memory backing | `GuestMemory`, `GUEST_MEMORY_PAGE_SIZE`, `DEFAULT_GUEST_MEMORY_BYTES` |
| Protocol payloads | Hibana message payloads for WASI P1 imports and memory growth | `protocol::*ReqMsg`, `protocol::*RetMsg`, `MemoryGrowReqMsg`, `MemoryGrowRetMsg` |
| ChoreoFS facts | object and fd facts a local role can use while answering admitted WASI calls | `ChoreoFsObjectSet`, `ChoreoFs`, `ChoreoFsOpen`, `ChoreoFsRead`, `ChoreoFsReadDir`, `ChoreoFsWrite`, `FdBindingTable` |

Application code should read the global choreography and the local-side endpoint
operations. It should not need to reverse-engineer a hidden syscall table or a
host callback registry.

## Runtime Contract

The runtime advances through one explicit operation:

```rust,ignore
let step = guest
    .resume_wasi_boundary(protocol::BudgetRun::new(run_id, generation, fuel))?;
```

Each resume returns exactly one visible state:

- `WasiBoundaryStep::ImportPending`: a supported WASI import was lowered to a
  typed request and must be sent through the endpoint, answered, and completed
  with the matching return value;
- `WasiBoundaryStep::MemoryGrowPending`: `memory.grow` was requested and must
  be sent through the endpoint, then granted or rejected by `MemoryGrowRetMsg`;
- `WasiBoundaryStep::BudgetExpired`: fuel ended before another visible
  boundary;
- `WasiBoundaryStep::Exit`: the guest called `proc_exit` or returned from start.

Unsupported imports fail closed while the import plan is built. Known imports
with wrong signatures fail before guest execution begins. Completion is linear:
`WasiImportPending::complete(...)` and `WasiMemoryGrowPending::complete(...)`
consume the pending value, so a response cannot be reused for a later import.
Each token retains an exclusive borrow of its original guest and fd bindings.
Completion takes only the typed response; it cannot be directed to another guest,
and execution cannot resume while the token remains live. `request()` on an
import returns a validated borrowed view; the token stores the VM call itself,
without a second call enum or a retained copy of the protocol request.
`HibanaWasiGuestStorage` is one-shot even when initialization fails, so partially
initialized in-place storage is never retried.
Every message payload has a stable Hibana `SCHEMA_ID`; malformed or
non-canonical bytes are rejected before decode. Multi-region ABI writeback is
prepared in full before publication, so an invalid later range cannot leave an
earlier guest-memory write committed.

Successful `args_sizes_get` / `environ_sizes_get` completions establish the
exact compact list layout accepted by the following `args_get` /
`environ_get`. The data completion must match that count and byte length
exactly; otherwise the pending call remains uncommitted.

The crate deliberately excludes:

- host filesystem fallback;
- socket runtime policy;
- component-model adaptation;
- UI or shell loop policy;
- syscall availability profiles;
- compatibility aliases for removed protocol variants;
- platform-family names in protocol labels, event variants, or feature names.

## Supported Profile

This is not a general-purpose WebAssembly engine or a complete implementation
of all WASI P1 imports. It is one bounded profile whose unsupported module
shapes and imports are rejected while the module is loaded.

The supported WASI P1 imports are:

```text
args_get              args_sizes_get       clock_res_get
clock_time_get        environ_get          environ_sizes_get
fd_close              fd_fdstat_get        fd_filestat_get
fd_prestat_dir_name   fd_prestat_get       fd_read
fd_readdir            fd_write             path_filestat_get
path_open             poll_oneoff          proc_exit
random_get
```

`poll_oneoff` accepts 1–16 WASI subscriptions: clocks and fd read/write
interests. Borrowed 48-byte subscription records retain userdata, clock ID,
nanosecond timeout/precision and relative/absolute flags. Borrowed 32-byte event
records carry the selected userdata/kind, errno, nbytes and hangup flag. Only
meaningful ABI fields enter the canonical wire encoding; padding is zero.
Replies are nonempty ordered subsequences of requested occurrences, including
duplicate userdata. A reply consumes each matching occurrence once.
The complete input and reserved output ranges, output count and disjoint event/
count regions are validated before any guest write. Input/output aliasing is
allowed after validation. Readiness is correspondence data, not I/O authority;
fd rights, incarnation and physical readiness remain the answering owner's job.
The format replaces the scalar poll format and uses distinct schema identities.
There is one bounded `no_std` path for Pico and host users.
I/O completion payloads carry at most 96 bytes. Writes may complete a valid
prefix and the guest may write the remainder. Directory requests must use a
buffer of at most 96 bytes. Larger directory buffers are rejected, because
silently shortening a directory read can be mistaken for end of directory.
Path payloads at most 40 bytes,
and the fd table holds 16 live bindings while accepting any `u8` fd number.

The current Wasm profile is bounded as follows:

| Area | Ceiling |
| --- | ---: |
| types / imports / functions / globals | 24 / 16 / 384 / 16 |
| parameters / results per function | 12 / 1 |
| value stack / locals / call frames | 128 / 32 / 64 |
| control frames / decoded control targets | 512 / 320 |
| `br_table` labels / table functions | 64 / 128 |
| data segments / element segments | 8 / 8 |

These are rejection ceilings, not truncation points. Raising one requires
remeasuring the embedded object budget and adding its exact boundary test.
`f32.sqrt` and `f64.sqrt` are rejected instead of being approximated; adding
them requires a correctly rounded `no_std` implementation and a measured Pico
flash budget.

## Hibana Integration

A WASI row is ordinary `hibana::g` choreography:

```rust,ignore
let fd_read = g::seq(
    g::send::<APP, ENV, protocol::FdReadReqMsg>(),
    g::send::<ENV, APP, protocol::FdReadRetMsg>(),
);

let memory_grow = g::seq(
    g::send::<APP, ENV, protocol::MemoryGrowReqMsg>(),
    g::send::<ENV, APP, protocol::MemoryGrowRetMsg>(),
);

let program = g::route(memory_grow, fd_read).roll();
```

The guest-running role is small because Hibana already owns endpoint progress.
The following is an excerpt; the repository examples contain the exhaustive,
compiled match over all admitted imports:

```rust,ignore
async fn run_guest<const ROLE: u8>(
    guest: &mut HibanaWasiGuest<'_>,
    endpoint: &mut hibana::Endpoint<'_, ROLE>,
) -> Result<i32, Error> {
    let mut run_id = 1u16;
    loop {
        match guest.resume_wasi_boundary(protocol::BudgetRun::new(run_id, 0, 100_000))? {
            WasiBoundaryStep::ImportPending(pending) => {
                match pending.request()? {
                    WasiImportRequest::FdRead(request) => {
                        endpoint.send::<protocol::FdReadReqMsg>(&request).await?;
                        let done = endpoint.recv::<protocol::FdReadRetMsg>().await?;
                        pending.complete(WasiImportCompletion::FdRead(done))?;
                    }
                    WasiImportRequest::FdWriteObject(request) => {
                        endpoint.send::<protocol::FdWriteObjectReqMsg>(&request).await?;
                        let done = endpoint.recv::<protocol::FdWriteObjectRetMsg>().await?;
                        pending.complete(WasiImportCompletion::FdWriteObject(done))?;
                    }
                    // Other admitted imports follow the same direct Hibana row shape:
                    // send the matching protocol::*ReqMsg, receive protocol::*RetMsg,
                    // then complete the pending import with WasiImportCompletion.
                }
            }
            WasiBoundaryStep::MemoryGrowPending(pending) => {
                let request = pending.request();
                endpoint.send::<protocol::MemoryGrowReqMsg>(&request).await?;
                let decision = endpoint.recv::<protocol::MemoryGrowRetMsg>().await?;
                pending.complete(decision)?;
            }
            WasiBoundaryStep::BudgetExpired(_) => run_id = run_id.wrapping_add(1),
            WasiBoundaryStep::Exit(exit) => return Ok(exit.status() as i32),
        }
    }
}
```

The answering role is ordinary Hibana local-side code. At route boundaries it
uses `offer()`. Inside the selected arm, it uses typed `recv()` and `send()` for
the request and return messages that the global choreography admitted.

```rust,ignore
let branch = endpoint.offer().await?;

if branch.label() == protocol::LABEL_WASI_FD_READ {
    let protocol::FdReadReq(request) = branch.recv::<protocol::FdReadReqMsg>().await?;
    let read = choreofs.fd_read(request);
    let (response, next_offset) = read.read_from(offset)?;
    offset = next_offset;
    endpoint.send::<protocol::FdReadRetMsg>(&response).await?;
}
```

If a guest reaches a supported import that the current choreography does not
contain, the endpoint operation fails as a Hibana local-side error. There is no
separate runtime-side support matrix that reauthorizes it.

## Memory Growth

`memory.grow` is a protocol boundary. The runtime stops before changing the
committed page count and sends `protocol::MemoryGrowReqMsg`.

The outside role replies with `protocol::MemoryGrowRetMsg`:

- grant: the runtime rechecks `GuestMemory` capacity and the module limit, then
  commits pages and returns the previous page count to the guest;
- reject: the runtime leaves committed pages unchanged and returns `u32::MAX`
  to the guest.

`GuestMemory` is caller-owned backing storage. This makes embedded budgets and
host harness budgets explicit instead of hiding allocation inside the engine.

## ChoreoFS

ChoreoFS is a typed object vocabulary for local roles that want a WASI guest's
ordinary `std::fs` calls to address choreography-owned objects.

The integration supplies paths, object contents, and fd bindings. Hibana's
projected protocol controls which requests the answering role can receive.
ChoreoFS interprets those received requests against the supplied object facts.

Typical flow:

```text
std::fs in the guest
  -> WASI P1 import
  -> protocol::PathOpenReqMsg / FdReadReqMsg / FdWriteReqMsg
  -> Hibana choreography admits or rejects progress
  -> answering role consumes the received request through ChoreoFS
  -> matching protocol::*RetMsg
```

Filesystem request messages yield a `ReceivedPayload` from `recv`. It can be
used once and cannot be constructed from local bytes. Pass it directly to the
matching ChoreoFS operation:

```rust
let request = io.recv::<protocol::PathOpenReqMsg>().await?;
let opened = objects.choreofs().path_open(request).opened_ret();
io.send::<protocol::PathOpenRetMsg>(&opened).await?;
```

The same rule applies to reads, writes, directory enumeration, file metadata,
and close. Their request types distinguish operations even when their byte
formats match. Raw request values remain available for constructing messages;
they cannot invoke ChoreoFS. Custom messages carrying a filesystem request and
application data implement `ChoreoFsRequest` and retain their `ReceivedPayload`
in the decoded result. Their codec must validate the complete request before
receive commits.

`ChoreoFsOpen`, `ChoreoFsRead`, `ChoreoFsReadDir`, and `ChoreoFsWrite` are
non-cloneable operation values. They expose the selected object facts and
produce the corresponding completion payloads. They retain the receive's
endpoint borrow until their last use. Finish the operation before sending its
completion. `FdWriteReq` and `FdWriteObjectReq` select distinct write rows;
ChoreoFS checks that the received row matches the object's fd binding.

`path_open` checks the requested base I/O mode against the material, its actual
binding, and its ledger rights. A read request cannot open a writer; conflicting
applicable modes and requests with no applicable I/O capability are denied.
As WASI permits, directory enumeration rights are inapplicable to files, and
byte-read rights are inapplicable to directories. Inheriting rights never become
base rights. Objects retain fixed capabilities. `read_write` objects borrow their contents
from the answering role. Each successful open returns only the I/O bindings
requested by that open, within the material and ledger rights. `fdstat` cannot
report rights missing from that live binding. This is not a mutable directory
inheritance implementation.

`path_open` preserves open and fd flags in its typed request. ChoreoFS rejects
a directory-only open on a file, exclusive creation of an existing object, and
truncate or append without write rights. The answering owner applies an admitted
truncate or append to its own storage. Directory reads with nonblocking flags
are supported for the ready in-memory listing. Other unsupported fd flags are
rejected. Schema identities distinguish these requests and duplex `fdstat`
responses from the earlier formats.

## Examples

The repository includes one guest program and two host choreographies:

| Path | Purpose |
| --- | --- |
| `examples/wasi_std_shell_app.rs` | a real `wasm32-wasip1` Rust `std` guest using `std::io` and `std::fs` |
| `examples/direct_choreofs_write_rejection` | demonstrates that a direct write does not advance when the ChoreoFS object write row is absent |
| `examples/sequenced_choreofs_write` | demonstrates that choreography can require reading `/objects/log` before writing `/outputs/led/green` |

Both hosts pass the environment's I/O endpoint to the role running the guest.
That role sends the actual WASI requests through the received endpoint. The
environment receives each request, applies the ChoreoFS operation and returns
its result. The guest returns the endpoint when it exits. The global protocol
contains the transfer, import order and return.

The initial `EndpointBinding` belongs to the concrete environment. All
transports reaching that environment share it, so another session cannot issue
a second endpoint for the same environment. File descriptors and object facts
identify data and operations. They do not replace the endpoint's protocol checks.

Run the demonstration:

```sh
bash scripts/check_wasi_shell_demo.sh
```

The guest uses ordinary Rust `std` APIs. The first host rejects an object write
absent from its protocol. The second allows the write after the required read.
`hibana-runtime` drives the guest and environment roles concurrently. Each
localside writes its Endpoint operations directly, with Rust async scopes
marking where concurrent work must finish.
The example transport uses in-process queues and wakes a waiting receiver when
a frame arrives. Its driver polls continuously, including under Miri; the
examples do not measure OS readiness costs or test network failure detection.

## Embedded Budget

The same public API is compiled for Pico 2 (`thumbv8m.main-none-eabi`). On ARM, a compile-time
assertion limits the VM object to 64 KiB. `DEFAULT_GUEST_MEMORY_BYTES` is one
64 KiB Wasm page, so the VM object plus default guest backing is bounded by
128 KiB before caller-owned Hibana session, transport, and application storage.
The Pico 2 link fixture reserves a further 24 KiB stack and checks a 160 KiB
combined RAM ceiling, including the fixture storage.

Guest memory remains caller-owned. `memory.grow` cannot commit beyond that
backing or the module limit. The hot path performs no allocation and uses
explicit fuel, bounded copies, compact typed payloads, and checked ABI ranges.
Host-only example code is not part of this resource claim.

`bash scripts/check_pico2.sh` executes a 16-interest poll guest on the host
and links the same runtime fixture for Cortex-M33. The fixture includes one
64 KiB linear memory, caller-owned VM storage and a 24 KiB stack reservation.
It checks a 160 KiB reserved-RAM limit and a 512 KiB flash-load limit, with no
allocator or separate board API. Linking does not establish physical Pico 2
execution, worst-case stack usage, or whole-application resource fit.

## Build And Test

Repository builds select the current canonical `../hibana` source. Keep that
source fixed while a gate runs. The proof gate uses Lean 4.30.0, selected by
`proofs/lean-toolchain`.

The package gate compiles the Cargo archive with that same core, records its
Git base, dirty patch and input hashes, and checks its resolved identity and
unchanged source. This is a development archive check. Publishing also requires
Hibana's declared version to be available on crates.io.

Run the full local gate:

```sh
bash scripts/check_runtime_gates.sh
```

Focused checks:

The Miri script uses GNU `timeout` to detect a stalled Endpoint execution.
On macOS it is provided by Homebrew's `coreutils` package.

```sh
cargo test --locked choreofs
cargo check --locked --example sequenced_choreofs_write
cargo check --locked --example direct_choreofs_write_rejection
bash scripts/check_miri.sh
bash scripts/check_wasi_shell_demo.sh
```

The gates cover import decoding, unsupported import rejection, guest-memory
bounds, atomic writeback, pending-call mismatch rejection, canonical
argument/environment payloads, memory-growth pending, fuel suspension, restart
behavior, ChoreoFS object lookup, example behavior, clippy,
Miri, Pico 2 compilation and resource linking, documentation, and package verification. CI runs
the same gate with current stable Rust and Miri `nightly-2026-05-28`.

## License

Licensed under either of Apache License, Version 2.0 or MIT license at your
option.

## Poll proof and verification

`bash scripts/check_poll.sh` runs all-target tests, Clippy, Pico 2
compilation, the affine ownership compile-fail test and Lean kernel checks.
Each Rust verification uses a temporary target that is deleted on success or
failure. The gate verifies 20 model theorems and 520 admission decisions exported
from actual Rust VM execution, plus 14 general path-rights theorems and 160
actual ChoreoFS admission decisions. Lean covers all rights masks, including
every 64-bit pattern, without a second solver model. [Proof scope](proofs/README.md) records the
unmodeled boundaries and the exact axiom audit.
