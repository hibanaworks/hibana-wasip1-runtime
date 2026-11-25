# hibana-wasip1-runtime

This development source replaces caller-supplied WASI completion with files
bound to actual Endpoints. Consumer globals/localsides still require migration;
this is not qualification of all ChoreoFix tasks. Progress tags are source
backups, not releases or full-application gate successes.

`hibana-wasip1-runtime` is a Rust 2024, `#![no_std]`, bounded WASI Preview 1
runtime boundary for Wasm guests that advance under Hibana choreography.

The crate is intentionally narrow. It parses and runs a WASI P1 guest, copies
data across the guest-memory ABI, lowers supported imports into typed Hibana
messages, and resumes the guest only after the matching typed completion is
received.

```text
WASI P1 guest
  -> GuestMemory
  -> HibanaWasiGuest::run()
  -> path/fd bound to its owned Endpoint
  -> typed request and matching reply
  -> Hibana Endpoint send::<protocol::*ReqMsg>() / recv::<protocol::*RetMsg>()
```

It depends on `hibana`; it does not define a second message system, a host
policy layer, or a filesystem fallback.

This development checkout uses Hibana `0.10.0` from the canonical sibling
`../hibana`, including its current changes under validation.

## Development dependency

Keep this repository beside the current `hibana` and `hibana-runtime` checkouts. Applications in the
same workspace select this source directly:

```toml
[dependencies]
hibana-wasip1-runtime = { path = "../hibana-wasip1-runtime" }
```

## What This Crate Is

This crate is for embedding a WASI P1 guest inside a Hibana protocol. The guest
executes until it reaches a visible boundary, and that boundary becomes a typed
protocol event.

The caller binds filesystem objects to real Endpoint values before executing
any Wasm. The runtime owns those bindings until exit and exchanges each import
through the bound endpoint. The receiver consumes the real `ReceivedPayload`
with ChoreoFS, operates on its data and sends the reply from that same global.
There is no public raw pending-call completion or closed-file mailbox API.

```rust,ignore
let files = ChoreoFsFiles::new(process_io)
    .file(ChoreoFsFile::new(review_object, review_endpoint))?;
let guest = storage.init(module, GuestMemory::new(memory), files)?;
let (exit, files) = guest.run().await?;
```

The mounted path, fd and initial descriptor metadata are immutable data.
Preopened files retain their declared read/write binding; those data do not
permit an operation absent from the global. Each mounted file owns its affine
Endpoint; no callback, permission table or second progress cursor selects a
business action after a generic close. Duplicate paths/fds are rejected before
execution. A mounted open must return its declared fd, and the directory owner
cannot return a mounted fd for another object. Unmounted directory objects and
process I/O use the root endpoint. The integration must put shared objects in
the mounted files; declaring them private directory data is not certification
of a shared-effect boundary.

ChoreoFS exposes projected operations to the guest; it does not choose the
guest's next command. The shell may attempt any supported file operation.
When a declared request is unavailable before admission, the driver returns
WASI `EACCES` without sending a reply, changing protocol progress or terminating
the guest. An unbound read/write descriptor returns `EBADF`. The same guest
and bindings remain usable for another operation or a later retry. Failures
after I/O has been accepted remain terminal; they cannot safely be retried as
though the original request had never happened.

An incoming choreography message can itself be the file's readable value:

```rust,ignore
type Notice<'bytes> = hibana::g::Msg<28, &'bytes [u8]>;
let mut bytes = [0; 512];
let file = ChoreoFsFile::new(notice_object, notice_endpoint)
    .read_as::<Notice>(&mut bytes);
let files = ChoreoFsFiles::new(process_io).file(file)?;
```

Opening an incoming file with WASI `NONBLOCK` makes an empty read return
`EAGAIN` rather than await a future message. The pending receive is cancelled
without consuming that message or advancing progress; the same guest can retry
or choose another object. Ordinary opens retain blocking reads. Open flags are
fd data stored with the existing binding, reported by fdstat and removed on
close; they grant no choreography operation. Reopening resets the flags.

The first nonempty read receives the actual `Notice` on that Endpoint. Later
chunks read its validated canonical bytes from the caller's buffer, followed
by EOF. A successful reopen starts the next receive in the same continuation.
This projection adds no `fd_read` request/reply pair, host command selection,
permission table or business adapter. The bound object still declares its fd
and descriptor data. An empty read consumes no message; a pre-admission refusal
returns an error for that read. An oversized accepted message aborts the run
without publishing a partial WASI reply. Owned Endpoint messages cannot be
mapped to file bytes. Received branch knowledge remains with the guest actor
and is available to that actor's other views through ordinary kernel progress.

An ordinary outgoing message can likewise be projected from the file's close:

```rust,ignore
let mut arguments = [0; 512];
let mut result = [0; 512];
let file = ChoreoFsFile::new(operation_object, operation_endpoint)
    .write_as::<Submit>(&mut arguments)
    .read_as::<Reply>(&mut result);
```

If one file accepts several request types, bind their wire contracts on the
same Endpoint with `write_as::<(Stage, Green)>`. Each close validates the bytes
against both codecs. Exactly one match sends that typed message. A malformed
or ambiguous write returns EINVAL before an Endpoint operation, so the guest
can correct its input on the same file. Pairs can nest for additional contracts.

The driver retains only bytes actually accepted by `fd_write`, with ordinary
truncate, overwrite and append semantics. An object-close validates their
canonical encoding and sends the declared `Submit` from the bound Endpoint.
It adds no generic close request or application dispatch step. Invalid bytes
return `EINVAL`; a send unavailable before admission returns `EACCES`, leaving
the same guest able to edit the input or retry. A caller buffer that cannot
retain the next write rejects it with `ENOSPC` before any write is sent.
Read-only closes do not submit a message. As with Endpoint send, a successful
close means transport acceptance; the actual effect and response are confirmed
by the receiver and the subsequent result read. Owned Endpoints cannot be
encoded as file bytes. Cancellation retains the original import and does not
permit reissuing an accepted message.

Several files can project different messages of the same Endpoint:

```rust,ignore
let files = ChoreoFsFiles::new(root).file(
    ChoreoFsFile::new(first_object, endpoint)
        .write_as::<First>(&mut first_input)
        .read_as::<FirstReply>(&mut first_result)
        .file(second_object)?
        .write_as::<Second>(&mut second_input)
        .read_as::<SecondReply>(&mut second_result),
)?;
```

These files share the one owned Endpoint and its continuation. Each retains
its own actual bytes and offsets. The shell chooses the file; the declared
choreography decides whether that message is admitted. No additional view,
current-operation table or application dispatch is needed. Duplicate paths and
fd values are rejected across the whole filesystem before execution.

`run()` retains the exact filesystem on cancellation. An interrupted import
remains pending in the interpreter and cannot be supplied another completion,
replayed or resumed with another run's filesystem. On successful exit, the
caller recovers the actual owned endpoints with `files.into_parts()` and
`file.into_endpoint()`. Initial storage is one-shot, including failed loads.

The public surfaces are bound guest/storage, filesystem bindings, guest memory,
WASI protocol payloads and receiver-side ChoreoFS materializations. All are
`no_std`; file storage grows with the declared bindings without heap allocation.

Unsupported imports fail closed while the import plan is built. Known imports
with wrong signatures fail before guest execution begins. Completion stays inside
the bound driver. Ordinary WASI rows require their actual Endpoint reply;
message-backed reads require the receive, and message-backed closes require
transport acceptance and any declared owned continuation.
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
Path payloads carry at most 64 bytes. A longer path returns WASI
`ENAMETOOLONG` before any Endpoint operation and leaves the guest available for
another call. Failed `path_open`/`path_filestat_get` calls do not write their output.
Fd metadata has one direct slot for each `u8` fd number. Mounted file
metadata is initialized with its actual Endpoint binding; no separate live-fd
capacity limits the number of mounted objects.

The current Wasm profile is bounded as follows:

| Area | Ceiling |
| --- | ---: |
| types / imports / functions / globals | 24 / 16 / 384 / 16 |
| parameters / results per function | 12 / 1 |
| value stack / locals / call frames | 128 / 32 / 64 |
| control frames / decoded control targets | 512 / 320 |
| `br_table` labels / table functions | 64 / 256 |
| data segments / element segments | 8 / 8 |

Element segments borrow their validated immutable function-index bytes from
the module. They do not each reserve another table-sized array; mutable table
contents remain instance data.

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

The guest-running role supplies its actual bound filesystem and awaits
`guest.run()`. ABI dispatch belongs to this library. Application business
receivers retain direct Endpoint receives, data/effect handling and replies;
they do not receive a generic file to reinterpret as another workflow.

The answering role is ordinary Hibana local-side code. At route boundaries it
uses `offer()`. Inside the selected arm, it uses typed `recv()` and `send()` for
the request and return messages that the global choreography admitted.

```rust,ignore
let branch = endpoint.offer().await?;

if branch.label() == protocol::LABEL_WASI_FD_READ {
    let received = branch.recv::<protocol::FdReadReqMsg>().await?;
    let read = choreofs.fd_read(received);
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

For a declared request rejected before admission, the guest receives WASI
`EACCES` without sending a frame or advancing the protocol. Read/write on an
fd without the corresponding binding returns `EBADF`. The same shell can
choose another operation or retry after the required communication; a failed
close does not remove its fd binding. Failures after admission, invalid replies
and failed owned transfers still stop the run. The host does not choose the
shell's next operation or manufacture successful protocol replies.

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

`ChoreoFsObjectSet::new` keeps the caller's array or borrowed slice of
`ChoreoFsObject` descriptions. `choreofs()` borrows those descriptions directly;
it does not copy paths, descriptor rights and materials into separate tables.
The runtime allocates nothing. Hosts may supply their own variable-length
storage without a different filesystem API. Descriptor binding generations
remain in the runtime's live binding table, rather than in immutable file data.

`path_open` checks the requested base I/O mode against the material, its actual
binding, and its descriptor rights. A read request cannot open a writer; conflicting
applicable modes and requests with no applicable I/O capability are denied.
As WASI permits, directory enumeration rights are inapplicable to files, and
byte-read rights are inapplicable to directories. Inheriting rights never become
base rights. Objects retain fixed capabilities. `read_write` objects borrow their contents
from the answering role. Each successful open returns only the I/O bindings
requested by that open, within the material and descriptor rights. `fdstat` cannot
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

The ordinary-message file projections are covered by real Wasm/Endpoint tests
and strict-provenance Miri. The poll and rights theorems do not establish a
refinement proof of the whole Rust filesystem driver or application effects.
