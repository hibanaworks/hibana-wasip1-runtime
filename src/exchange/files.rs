//! Files bind path/fd data to real Endpoint values before interpreter execution.
use super::*;
use crate::choreofs::ChoreoFsObject;
use hibana::{Endpoint, EndpointBorrow, EndpointPeers, SendRequest};

/// File projections own one actual protocol view for all their operations.
/// It cannot be cloned, rebound or completed with a caller-supplied reply.
pub struct ChoreoFsFile<'run, const ROLE: u8, Objects> {
    endpoint: Endpoint<'run, ROLE>,
    objects: Objects,
}

/// A close can wait for its peer's unit acknowledgement or receive an owned
/// Endpoint before the Wasm import completes. Only an owned result needs storage.
pub trait ChoreoFsClose: sealed::Close {}
impl<M: sealed::Close> ChoreoFsClose for M {}

/// A file read can consume an ordinary message from its bound Endpoint.
/// Implementations are sealed; owned Endpoint payloads cannot become file bytes.
pub trait ChoreoFsRead: sealed::Read {}
impl<M: sealed::Read> ChoreoFsRead for M {}

/// Ordinary messages that can be sent from their file's actual Endpoint.
/// The driver validates buffered wire bytes before admitting the send.
pub trait ChoreoFsWrite: sealed::Write {}
impl<M: sealed::SendBytes> ChoreoFsWrite for M {}

impl<'path, 'run, const ROLE: u8> ChoreoFsFile<'run, ROLE, (sealed::Object<'path, 'run>, ())> {
    pub fn new(object: ChoreoFsObject<'path>, endpoint: Endpoint<'run, ROLE>) -> Self {
        Self {
            endpoint,
            objects: (sealed::Object::new(object), ()),
        }
    }
}

impl<'path, 'run, const ROLE: u8, Read: ChoreoFsRead, Write: sealed::Write, More>
    ChoreoFsFile<'run, ROLE, (sealed::Object<'path, 'run, (), Read, Write>, More)>
{
    /// Await the projected completion message after a successful close.
    /// A unit message acknowledges the operation. An Endpoint message also
    /// transfers the continuation into the file. A rejected close awaits neither.
    ///
    /// ```compile_fail,E0277
    /// use hibana::{Endpoint, g};
    /// use hibana_wasip1_runtime::{ChoreoFsFile, choreofs::ChoreoFsObject};
    /// fn forged<'run>(object: ChoreoFsObject<'static>, endpoint: Endpoint<'run, 0>) {
    ///     ChoreoFsFile::new(object, endpoint).close_with::<g::Msg<1, u32>>();
    /// }
    /// ```
    pub fn close_with<M: ChoreoFsClose>(
        self,
    ) -> ChoreoFsFile<'run, ROLE, (sealed::Object<'path, 'run, M, Read, Write>, More)> {
        let (object, more) = self.objects;
        ChoreoFsFile {
            endpoint: self.endpoint,
            objects: (
                sealed::Object {
                    path: object.path,
                    fd: object.fd,
                    binding: object.binding,
                    receipt: M::empty(),
                    incoming: object.incoming,
                    outgoing: object.outgoing,
                },
                more,
            ),
        }
    }
}

impl<'path, 'run, const ROLE: u8, Close: ChoreoFsClose, Write: sealed::Write, More>
    ChoreoFsFile<'run, ROLE, (sealed::Object<'path, 'run, Close, (), Write>, More)>
{
    /// Project one ordinary receive as this file's readable byte stream.
    /// Each successful open starts a new receive. Chunked reads consume that
    /// received value once, preserving its remaining bytes in caller storage.
    /// Neither a WASI read-request frame nor a second authorization is added.
    /// The bytes are the message's canonical wire encoding. A zero-length read
    /// does not receive a message. An unavailable receive returns WASI EACCES;
    /// insufficient storage after a receive is terminal, without a partial ABI
    /// reply. The storage remains exclusively borrowed until the file is dropped.
    ///
    /// ```compile_fail,E0277
    /// use hibana::{Endpoint, g};
    /// use hibana_wasip1_runtime::{ChoreoFsFile, choreofs::ChoreoFsObject};
    /// fn owned<'run>(object: ChoreoFsObject<'static>, endpoint: Endpoint<'run, 0>, bytes: &mut [u8]) {
    ///     ChoreoFsFile::new(object, endpoint).read_as::<g::Msg<1, Endpoint<1>>>(bytes);
    /// }
    /// ```
    ///
    /// ```compile_fail,E0506
    /// use hibana::{Endpoint, g};
    /// use hibana_wasip1_runtime::{ChoreoFsFile, choreofs::ChoreoFsObject};
    /// fn alias<'run>(object: ChoreoFsObject<'static>, endpoint: Endpoint<'run, 0>) {
    ///     let mut bytes = [0; 8];
    ///     let file = ChoreoFsFile::new(object, endpoint)
    ///         .read_as::<g::Msg<1, &[u8]>>(&mut bytes);
    ///     bytes[0] = 1;
    ///     drop(file);
    /// }
    /// ```
    pub fn read_as<'buffer, M: ChoreoFsRead + hibana::g::Message>(
        self,
        bytes: &'buffer mut [u8],
    ) -> ChoreoFsFile<'run, ROLE, (sealed::Object<'buffer, 'run, Close, M, Write>, More)>
    where
        'path: 'buffer,
    {
        let (object, more) = self.objects;
        ChoreoFsFile {
            endpoint: self.endpoint,
            objects: (
                sealed::Object {
                    path: object.path,
                    fd: object.fd,
                    binding: object.binding,
                    receipt: object.receipt,
                    incoming: M::storage(bytes),
                    outgoing: Write::shorten(object.outgoing),
                },
                more,
            ),
        }
    }
}

impl<'path, 'run, const ROLE: u8, Close: ChoreoFsClose, Read: ChoreoFsRead, More>
    ChoreoFsFile<'run, ROLE, (sealed::Object<'path, 'run, Close, Read, ()>, More)>
{
    /// Project this file's object-close as one ordinary message send. Accepted
    /// write prefixes are retained in exclusive caller storage, using ordinary
    /// open/truncate/append semantics. Malformed payloads fail with EINVAL before
    /// the send; an unavailable send returns EACCES without losing the guest.
    /// A successful close means transport acceptance. Read the actual result
    /// through `read_as` when the application needs its peer's completed effect.
    /// With WASI NONBLOCK, a source predecessor on another view returns EAGAIN
    /// before any transport send. After preparation, close awaits that same
    /// send, including transport backpressure; it never retries accepted I/O.
    /// No object-close request/reply frames are added to this send's source.
    /// A pair of contracts, such as `(Stage, Green)`, accepts bytes matching
    /// exactly one payload codec. Pairs may nest. No match or an ambiguous
    /// match returns EINVAL before contacting either peer.
    ///
    /// ```compile_fail,E0277
    /// use hibana::Endpoint;
    /// use hibana_wasip1_runtime::{ChoreoFsFile, choreofs::ChoreoFsObject};
    /// fn empty<'run>(object: ChoreoFsObject<'static>, endpoint: Endpoint<'run, 0>, bytes: &mut [u8]) {
    ///     ChoreoFsFile::new(object, endpoint).write_as::<()>(bytes);
    /// }
    /// ```
    ///
    /// ```compile_fail,E0277
    /// use hibana::{Endpoint, g};
    /// use hibana_wasip1_runtime::{ChoreoFsFile, choreofs::ChoreoFsObject};
    /// fn owned<'run>(object: ChoreoFsObject<'static>, endpoint: Endpoint<'run, 0>, bytes: &mut [u8]) {
    ///     ChoreoFsFile::new(object, endpoint).write_as::<g::Msg<1, Endpoint<1>>>(bytes);
    /// }
    /// ```
    ///
    /// ```compile_fail,E0506
    /// use hibana::{Endpoint, g};
    /// use hibana_wasip1_runtime::{ChoreoFsFile, choreofs::ChoreoFsObject};
    /// fn alias<'run>(object: ChoreoFsObject<'static>, endpoint: Endpoint<'run, 0>) {
    ///     let mut bytes = [0; 8];
    ///     let file = ChoreoFsFile::new(object, endpoint).write_as::<g::Msg<1, &[u8]>>(&mut bytes);
    ///     bytes[0] = 1;
    ///     drop(file);
    /// }
    /// ```
    pub fn write_as<'buffer, M: ChoreoFsWrite>(
        self,
        bytes: &'buffer mut [u8],
    ) -> ChoreoFsFile<'run, ROLE, (sealed::Object<'buffer, 'run, Close, Read, M>, More)>
    where
        'path: 'buffer,
    {
        let (object, more) = self.objects;
        ChoreoFsFile {
            endpoint: self.endpoint,
            objects: (
                sealed::Object {
                    path: object.path,
                    fd: object.fd,
                    binding: object.binding,
                    receipt: object.receipt,
                    incoming: Read::shorten(object.incoming),
                    outgoing: M::storage(bytes),
                },
                more,
            ),
        }
    }
}

impl<'run, const ROLE: u8, Objects> ChoreoFsFile<'run, ROLE, Objects> {
    pub fn into_endpoint(self) -> Endpoint<'run, ROLE> {
        self.endpoint
    }
}

impl<'run, const ROLE: u8, Objects: sealed::Objects<'run>> ChoreoFsFile<'run, ROLE, Objects> {
    /// Add another file projection of this same affine Endpoint. Each object's
    /// bytes and codecs are separate; all operations use the one continuation.
    /// No endpoint is cloned or reattached, and no task phase is inferred.
    pub fn file<'path>(
        self,
        object: ChoreoFsObject<'path>,
    ) -> Result<ChoreoFsFile<'run, ROLE, (sealed::Object<'path, 'run>, Objects)>, ExchangeError>
    {
        validate_file(object.path(), object.fd().fd(), &self.objects)?;
        Ok(ChoreoFsFile {
            endpoint: self.endpoint,
            objects: (sealed::Object::new(object), self.objects),
        })
    }
}

/// Caller-owned filesystem bindings. `root` owns process I/O and unmounted
/// directory entries; mounted objects use their owning Endpoint's continuation.
/// The recursive storage grows with the number of declared files, without heap
/// allocation, erased callbacks, an owner table or a second protocol cursor.
pub struct ChoreoFsFiles<'run, const ROOT: u8, Files = ()> {
    root: Endpoint<'run, ROOT>,
    files: Files,
}

impl<'run, const ROOT: u8> ChoreoFsFiles<'run, ROOT> {
    pub fn new(root: Endpoint<'run, ROOT>) -> Self {
        Self { root, files: () }
    }
}

impl<'run, const ROOT: u8, Files: sealed::Mounted> ChoreoFsFiles<'run, ROOT, Files> {
    /// Bind an object's path and fd to its actual affine protocol authority.
    /// Duplicate paths/fds and noncanonical paths are rejected before any Wasm
    /// instruction or Endpoint operation executes.
    pub fn file<File: sealed::File<'run>>(
        self,
        file: File,
    ) -> Result<ChoreoFsFiles<'run, ROOT, (File, Files)>, ExchangeError>
    where
        (File, Files): sealed::Mounted,
    {
        file.validate(&self.files)?;
        Ok(ChoreoFsFiles {
            root: self.root,
            files: (file, self.files),
        })
    }

    /// Recover the original owned endpoints after the guest has exited. During
    /// execution the bindings remain private inside the guest's storage.
    pub fn into_parts(self) -> (Endpoint<'run, ROOT>, Files) {
        (self.root, self.files)
    }
}

/// Only filesystem bindings built from actual Endpoints implement this trait.
/// It deliberately has no application-provided dispatch/completion callback.
pub trait ChoreoFsBindings: sealed::Bindings {}
impl<const ROOT: u8, F: sealed::Mounted> ChoreoFsBindings for ChoreoFsFiles<'_, ROOT, F> {}

/// An interpreter and its bound filesystem. All WASI completion is private to
/// the driver which sends the actual request and receives its actual reply.
pub struct HibanaWasiGuest<'module, Files: ChoreoFsBindings> {
    machine: WasiMachine<'module>,
    files: Option<Files>,
}

/// Caller-supplied, one-shot storage; initialization never moves a large guest.
///
/// Fd metadata cannot substitute for actual Endpoint authority:
/// ```compile_fail,E0277
/// use hibana_wasip1_runtime::{GuestMemory, HibanaWasiGuestStorage};
/// fn unbound(module: &[u8], memory: &mut [u8]) {
///     let mut storage = HibanaWasiGuestStorage::uninit();
///     storage.init(module, GuestMemory::new(memory), ());
/// }
/// ```
/// A caller-created reply cannot complete an interpreter operation:
/// ```compile_fail,E0599
/// use hibana_wasip1_runtime::{ChoreoFsBindings, HibanaWasiGuest, protocol};
/// fn forged<F: ChoreoFsBindings>(guest: &mut HibanaWasiGuest<F>) {
///     guest.complete(protocol::FdClosedRet(protocol::FdClosed::new(4)));
/// }
/// ```
/// Bound endpoints cannot also be used independently:
/// ```compile_fail,E0382
/// use hibana::{Endpoint, g};
/// use hibana_wasip1_runtime::ChoreoFsFiles;
/// async fn alias<'run>(mut endpoint: Endpoint<'run, 0>) {
///     let files = ChoreoFsFiles::new(endpoint);
///     endpoint.send::<g::Msg<1, u32>>(&1).await.unwrap();
///     drop(files);
/// }
/// ```
/// A running guest cannot be supplied another run's endpoint:
/// ```compile_fail,E0061
/// use hibana::{Endpoint, EndpointBorrow, EndpointPeers};
/// use hibana_wasip1_runtime::{ChoreoFsBindings, HibanaWasiGuest};
/// async fn replace<'run, F: ChoreoFsBindings>(guest: &mut HibanaWasiGuest<'run, F>, other: Endpoint<'run, 0>) {
///     guest.run(other).await.unwrap();
/// }
/// ```
pub struct HibanaWasiGuestStorage<'module, Files: ChoreoFsBindings> {
    slot: MaybeUninit<HibanaWasiGuest<'module, Files>>,
    state: GuestStorageState,
}

impl<'module, Files: ChoreoFsBindings> HibanaWasiGuestStorage<'module, Files> {
    pub const fn uninit() -> Self {
        Self {
            slot: MaybeUninit::uninit(),
            state: GuestStorageState::Vacant,
        }
    }

    pub fn init(
        &mut self,
        module: &'module [u8],
        memory: GuestMemory<'module>,
        files: Files,
    ) -> Result<&mut HibanaWasiGuest<'module, Files>, ExchangeError> {
        if self.state != GuestStorageState::Vacant {
            return Err(ExchangeError::GuestStorageConsumed);
        }
        self.state = GuestStorageState::Failed;
        let bindings = files.initial_bindings();
        let dst = self.slot.as_mut_ptr();
        // SAFETY: the slot is aligned and exclusively borrowed. The machine
        // initializer writes its entire field before the infallible files write.
        // Failure leaves no initialized files or guest for Drop to inspect.
        unsafe {
            WasiMachine::init_in_place(
                core::ptr::addr_of_mut!((*dst).machine),
                module,
                memory,
                bindings,
            )?;
            core::ptr::addr_of_mut!((*dst).files).write(Some(files));
        }
        self.state = GuestStorageState::Initialized;
        // SAFETY: both fields were initialized above, and the one-shot state
        // prevents subsequent initialization while this borrow or storage lives.
        Ok(unsafe { &mut *dst })
    }
}

impl<F: ChoreoFsBindings> Drop for HibanaWasiGuestStorage<'_, F> {
    fn drop(&mut self) {
        if self.state == GuestStorageState::Initialized {
            // SAFETY: only successful complete initialization publishes this state.
            unsafe {
                self.slot.assume_init_drop();
            }
        }
    }
}

impl<F: ChoreoFsBindings> HibanaWasiGuest<'_, F> {
    /// Run the real Wasm through its bound Endpoints. Cancellation retains these
    /// exact bindings; an interrupted import cannot be replayed or supplied with
    /// a different filesystem. Only a completed exit returns the owned bindings.
    pub async fn run(&mut self) -> Result<(Exit, F), ExchangeError> {
        self.run_with_read_interrupt(core::future::pending).await
    }

    /// Run with a terminal interrupt source for blocking reads on files bound
    /// with `read_as`. Start waiting for a signal only when the real receive is
    /// pending. A ready receive wins. A signal returns WASI ECANCELED for this
    /// read and leaves the message available to a later receive. Dropping the
    /// signal future withdraws the wait when the read finishes normally.
    pub async fn run_with_read_interrupt(
        &mut self,
        mut interrupted: impl AsyncFnMut(),
    ) -> Result<(Exit, F), ExchangeError> {
        let files = self
            .files
            .as_mut()
            .ok_or(ExchangeError::GuestFilesConsumed)?;
        let mut fuel_id = 0u16;
        loop {
            let interrupt = core::pin::pin!(async { interrupted().await });
            match self
                .machine
                .resume_wasi_boundary(protocol::BudgetRun::new(fuel_id, 0, 100_000), interrupt)?
            {
                WasiBoundaryStep::ImportPending(pending) => files.exchange(pending).await?,
                WasiBoundaryStep::MemoryGrowPending(pending) => files.grow(pending).await?,
                WasiBoundaryStep::BudgetExpired(expired) => {
                    fuel_id = expired.run_id().wrapping_add(1);
                    hibana_runtime::yield_now().await;
                }
                WasiBoundaryStep::Exit(exit) => {
                    return Ok((
                        exit,
                        self.files.take().ok_or(ExchangeError::GuestFilesConsumed)?,
                    ));
                }
            }
        }
    }

    pub fn import_plan_diagnostics(&self) -> ImportPlanDiagnostics {
        self.machine.import_plan_diagnostics()
    }
}

fn canonical(path: &[u8]) -> bool {
    !path.is_empty()
        && !path.starts_with(b"/")
        && path
            .split(|b| *b == b'/')
            .all(|part| !part.is_empty() && part != b"." && part != b".." && !part.contains(&0))
}

fn validate_file<'run>(
    path: &[u8],
    fd: u8,
    objects: &impl sealed::Objects<'run>,
) -> Result<(), ExchangeError> {
    if !canonical(path) {
        return Err(ExchangeError::InvalidFilePath);
    }
    if fd <= 3 || objects.contains_fd(fd) || objects.contains_path(path) {
        return Err(ExchangeError::DuplicateFileBinding { fd });
    }
    Ok(())
}

fn normalized(path: &[u8]) -> &[u8] {
    let mut path = path;
    while let Some(rest) = path.strip_prefix(b"/").or_else(|| path.strip_prefix(b"./")) {
        path = rest;
    }
    path
}

// The sealed implementation traits are public only for Rust's supertrait
// sealing pattern. Their interpreter tokens remain inaccessible to callers.
#[expect(
    private_interfaces,
    reason = "sealed implementation methods use private interpreter tokens"
)]
mod sealed {
    use super::*;
    use hibana::runtime::wire::{Payload, ReceivedPayload, WireEncode, WirePayload};

    // A mount accepts only an actual file of this run, while preserving its
    // concrete type so into_parts can return the original owned Endpoints.
    pub trait File<'run> {
        fn validate(&self, mounted: &impl Mounted) -> Result<(), ExchangeError>;
    }
    impl<'run, const ROLE: u8, O: Objects<'run>> File<'run> for ChoreoFsFile<'run, ROLE, O> {
        fn validate(&self, mounted: &impl Mounted) -> Result<(), ExchangeError> {
            self.objects.validate(mounted)
        }
    }

    pub struct Object<
        'path,
        'run,
        C: ChoreoFsClose = (),
        R: ChoreoFsRead = (),
        W: sealed::Write = (),
    > {
        pub(super) path: &'path [u8],
        pub(super) fd: u8,
        pub(super) binding: FdBinding,
        pub(super) receipt: C::Storage<'run>,
        pub(super) incoming: R::Storage<'path>,
        pub(super) outgoing: W::Storage<'path>,
    }
    impl<'path, 'run> Object<'path, 'run, (), (), ()> {
        pub(super) fn new(object: ChoreoFsObject<'path>) -> Self {
            Self {
                path: object.path(),
                fd: object.fd().fd(),
                binding: object.initial_binding(),
                receipt: (),
                incoming: (),
                outgoing: (),
            }
        }
    }

    pub struct Incoming<'buffer> {
        bytes: &'buffer mut [u8],
        length: Option<usize>,
        offset: usize,
    }

    // The canonical wire contract remains P's. File I/O keeps that encoding
    // instead of constructing an application value or changing its schema.
    struct EncodedPayload<'a, P>(&'a [u8], core::marker::PhantomData<P>);

    impl<P: WirePayload> WireEncode for EncodedPayload<'_, P> {
        fn encode_into(&self, output: &mut [u8]) -> Result<usize, CodecError> {
            output
                .get_mut(..self.0.len())
                .ok_or(CodecError::Truncated)?
                .copy_from_slice(self.0);
            Ok(self.0.len())
        }
    }

    impl<P: WirePayload> WirePayload for EncodedPayload<'_, P> {
        const SCHEMA_ID: u32 = P::SCHEMA_ID;
        type Decoded<'a> = &'a [u8];
        fn validate_payload(input: Payload<'_>) -> Result<(), CodecError> {
            P::validate_payload(input)
        }
        fn decode_validated_payload<'a>(input: ReceivedPayload<'a, Self>) -> &'a [u8] {
            input.as_bytes()
        }
    }

    pub trait Read {
        type Storage<'buffer>;
        fn storage(bytes: &mut [u8]) -> Self::Storage<'_>;
        fn shorten<'long: 'short, 'short>(storage: Self::Storage<'long>) -> Self::Storage<'short>;
        fn open(storage: &mut Self::Storage<'_>);
        fn read<'borrow, 'run, const ROLE: u8>(
            storage: &mut Self::Storage<'_>,
            endpoint: &mut EndpointBorrow<'borrow, 'run, ROLE>,
            request: (protocol::FdRead, u16),
        ) -> impl core::future::Future<Output = Result<Option<protocol::FdReadDoneRet>, ExchangeError>>;
    }
    impl Read for () {
        type Storage<'buffer> = ();
        fn storage(_: &mut [u8]) {}
        fn shorten<'long: 'short, 'short>(_: ()) {}
        fn open(_: &mut ()) {}
        async fn read<'borrow, 'run, const ROLE: u8>(
            _: &mut Self::Storage<'_>,
            _: &mut EndpointBorrow<'borrow, 'run, ROLE>,
            _: (protocol::FdRead, u16),
        ) -> Result<Option<protocol::FdReadDoneRet>, ExchangeError> {
            Ok(None)
        }
    }
    impl<const LABEL: u8, P: WirePayload + WireEncode> Read for hibana::g::Msg<LABEL, P> {
        type Storage<'buffer> = Incoming<'buffer>;
        fn storage(bytes: &mut [u8]) -> Incoming<'_> {
            Incoming {
                bytes,
                length: None,
                offset: 0,
            }
        }
        fn shorten<'long: 'short, 'short>(storage: Incoming<'long>) -> Incoming<'short> {
            storage
        }
        fn open(storage: &mut Incoming<'_>) {
            storage.length = None;
            storage.offset = 0;
        }
        async fn read<'borrow, 'run, const ROLE: u8>(
            storage: &mut Self::Storage<'_>,
            endpoint: &mut EndpointBorrow<'borrow, 'run, ROLE>,
            (request, flags): (protocol::FdRead, u16),
        ) -> Result<Option<protocol::FdReadDoneRet>, ExchangeError> {
            if request.max_len() == 0 {
                return Ok(Some(protocol::FdReadDoneRet(protocol::FdReadDone::new(
                    request.fd(),
                    &[],
                )?)));
            }
            let length = match storage.length {
                Some(length) => length,
                None => {
                    use core::{future::Future, task::Poll};
                    let mut receive = core::pin::pin!(
                        endpoint.recv::<hibana::g::Msg<LABEL, EncodedPayload<P>>>()
                    );
                    let received = core::future::poll_fn(|cx| match receive.as_mut().poll(cx) {
                        Poll::Ready(result) => Poll::Ready(Some(result)),
                        Poll::Pending if flags & 4 != 0 => Poll::Ready(None),
                        Poll::Pending => Poll::Pending,
                    })
                    .await;
                    let Some(received) = received else {
                        return Ok(Some(protocol::FdReadDoneRet(
                            protocol::FdReadDone::new_with_errno(request.fd(), &[], 6)?,
                        )));
                    };
                    let received = received?;
                    let available = storage.bytes.len();
                    let target = storage.bytes.get_mut(..received.len()).ok_or(
                        ExchangeError::IncomingMessageTooLarge {
                            capacity: available,
                            received: received.len(),
                        },
                    )?;
                    target.copy_from_slice(received);
                    storage.length = Some(received.len());
                    received.len()
                }
            };
            let end = length.min(storage.offset + request.max_len() as usize);
            let reply = protocol::FdReadDoneRet(protocol::FdReadDone::new(
                request.fd(),
                &storage.bytes[storage.offset..end],
            )?);
            storage.offset = end;
            Ok(Some(reply))
        }
    }

    pub struct Outgoing<'buffer> {
        bytes: &'buffer mut [u8],
        length: usize,
        offset: usize,
        flags: u16,
    }

    pub trait Write {
        type Storage<'buffer>: 'buffer;
        fn storage(bytes: &mut [u8]) -> Self::Storage<'_>;
        fn shorten<'long: 'short, 'short>(storage: Self::Storage<'long>) -> Self::Storage<'short>;
        fn open(storage: &mut Self::Storage<'_>, request: protocol::PathOpen);
        fn prepare(storage: &Self::Storage<'_>, request: protocol::FdWrite) -> bool;
        fn written(
            storage: &mut Self::Storage<'_>,
            request: protocol::FdWrite,
            reply: protocol::FdWriteDone,
        ) -> Result<(), ExchangeError>;
        fn close<'buffer, 'borrow, 'run, const ROLE: u8>(
            storage: &mut Self::Storage<'buffer>,
            endpoint: &mut EndpointBorrow<'borrow, 'run, ROLE>,
            fd: u8,
        ) -> impl core::future::Future<Output = Result<Option<protocol::FdClosedRet>, ExchangeError>>;
    }
    impl Write for () {
        type Storage<'buffer> = ();
        fn storage(_: &mut [u8]) {}
        fn shorten<'long: 'short, 'short>(_: ()) {}
        fn open(_: &mut (), _: protocol::PathOpen) {}
        fn prepare(_: &(), _: protocol::FdWrite) -> bool {
            true
        }
        fn written(
            _: &mut (),
            _: protocol::FdWrite,
            _: protocol::FdWriteDone,
        ) -> Result<(), ExchangeError> {
            Ok(())
        }
        async fn close<'buffer, 'borrow, 'run, const ROLE: u8>(
            _: &mut (),
            _: &mut EndpointBorrow<'borrow, 'run, ROLE>,
            _: u8,
        ) -> Result<Option<protocol::FdClosedRet>, ExchangeError> {
            Ok(None)
        }
    }
    pub trait SendBytes {
        type Selected;
        fn select(bytes: &[u8]) -> Result<Option<Self::Selected>, CodecError>;
        fn send<const ROLE: u8>(
            selected: Self::Selected,
            bytes: &[u8],
            flags: u16,
            endpoint: &mut EndpointBorrow<'_, '_, ROLE>,
            fd: u8,
        ) -> impl core::future::Future<Output = Result<Option<protocol::FdClosedRet>, ExchangeError>>;
    }

    impl<const LABEL: u8, P: WirePayload + WireEncode> SendBytes for hibana::g::Msg<LABEL, P> {
        type Selected = ();

        fn select(bytes: &[u8]) -> Result<Option<()>, CodecError> {
            Ok(P::validate_payload(Payload::new(bytes)).ok())
        }

        async fn send<const ROLE: u8>(
            (): (),
            bytes: &[u8],
            flags: u16,
            endpoint: &mut EndpointBorrow<'_, '_, ROLE>,
            fd: u8,
        ) -> Result<Option<protocol::FdClosedRet>, ExchangeError> {
            let payload = EncodedPayload::<P>(bytes, core::marker::PhantomData);
            let mut sending = core::pin::pin!(
                endpoint.send::<hibana::g::Msg<LABEL, EncodedPayload<P>>>(&payload)
            );
            if flags & 4 != 0 {
                match core::future::poll_fn(|cx| {
                    core::task::Poll::Ready(sending.as_mut().poll_admission(cx))
                })
                .await
                {
                    core::task::Poll::Pending => {
                        return Ok(Some(protocol::FdClosedRet(
                            protocol::FdClosed::new_with_errno(fd, 6),
                        )));
                    }
                    core::task::Poll::Ready(result) => result?,
                }
            }
            sending.await?;
            Ok(Some(protocol::FdClosedRet(protocol::FdClosed::new(fd))))
        }
    }

    pub enum Selected<L, R> {
        Left(L),
        Right(R),
    }

    impl<L: SendBytes, R: SendBytes> SendBytes for (L, R) {
        type Selected = Selected<L::Selected, R::Selected>;

        fn select(bytes: &[u8]) -> Result<Option<Self::Selected>, CodecError> {
            match (L::select(bytes)?, R::select(bytes)?) {
                (Some(left), None) => Ok(Some(Selected::Left(left))),
                (None, Some(right)) => Ok(Some(Selected::Right(right))),
                (None, None) => Ok(None),
                (Some(_), Some(_)) => Err(CodecError::Malformed),
            }
        }

        async fn send<const ROLE: u8>(
            selected: Self::Selected,
            bytes: &[u8],
            flags: u16,
            endpoint: &mut EndpointBorrow<'_, '_, ROLE>,
            fd: u8,
        ) -> Result<Option<protocol::FdClosedRet>, ExchangeError> {
            match selected {
                Selected::Left(left) => L::send(left, bytes, flags, endpoint, fd).await,
                Selected::Right(right) => R::send(right, bytes, flags, endpoint, fd).await,
            }
        }
    }

    impl<M: SendBytes> Write for M {
        type Storage<'buffer> = Outgoing<'buffer>;
        fn storage(bytes: &mut [u8]) -> Outgoing<'_> {
            Outgoing {
                bytes,
                length: 0,
                offset: 0,
                flags: 0,
            }
        }
        fn shorten<'long: 'short, 'short>(storage: Outgoing<'long>) -> Outgoing<'short> {
            storage
        }
        fn open(storage: &mut Outgoing<'_>, request: protocol::PathOpen) {
            if request.open_flags() & 8 != 0 {
                storage.length = 0;
            }
            storage.offset = 0;
            storage.flags = request.fd_flags();
        }
        fn prepare(storage: &Outgoing<'_>, request: protocol::FdWrite) -> bool {
            let start = if storage.flags & 1 != 0 {
                storage.length
            } else {
                storage.offset
            };
            start
                .checked_add(request.len())
                .is_some_and(|end| end <= storage.bytes.len())
        }
        fn written(
            storage: &mut Outgoing<'_>,
            request: protocol::FdWrite,
            reply: protocol::FdWriteDone,
        ) -> Result<(), ExchangeError> {
            if request.fd() != reply.fd() {
                return Err(ExchangeError::ReturnFdMismatch {
                    import: WasiImport::FdWriteObject,
                    expected_fd: request.fd(),
                    actual_fd: reply.fd(),
                });
            }
            let count = usize::from(reply.written());
            if count > request.len() {
                return Err(CodecError::Malformed.into());
            }
            let start = if storage.flags & 1 != 0 {
                storage.length
            } else {
                storage.offset
            };
            let end = start.checked_add(count).ok_or(CodecError::Malformed)?;
            // prepare checked the entire request before any write was admitted.
            let target = storage
                .bytes
                .get_mut(start..end)
                .ok_or(CodecError::Malformed)?;
            target.copy_from_slice(&request.as_bytes()[..count]);
            storage.length = storage.length.max(end);
            storage.offset = end;
            Ok(())
        }
        async fn close<'buffer, 'borrow, 'run, const ROLE: u8>(
            storage: &mut Self::Storage<'buffer>,
            endpoint: &mut EndpointBorrow<'borrow, 'run, ROLE>,
            fd: u8,
        ) -> Result<Option<protocol::FdClosedRet>, ExchangeError> {
            let bytes = &storage.bytes[..storage.length];
            let Ok(Some(selected)) = M::select(bytes) else {
                return Ok(Some(protocol::FdClosedRet(
                    protocol::FdClosed::new_with_errno(fd, 28),
                )));
            };
            M::send(selected, bytes, storage.flags, endpoint, fd).await
        }
    }

    pub trait Close {
        type Value<'run>: EndpointPeers;
        type Storage<'run>: EndpointPeers;
        fn empty<'run>() -> Self::Storage<'run>;
        fn store<'run>(storage: &mut Self::Storage<'run>, value: Self::Value<'run>);
        fn receive<'borrow, 'run, const ROLE: u8>(
            endpoint: &mut EndpointBorrow<'borrow, 'run, ROLE>,
        ) -> impl core::future::Future<Output = Result<Self::Value<'run>, ExchangeError>>;
    }
    impl Close for () {
        type Value<'run> = ();
        type Storage<'run> = ();
        fn empty<'run>() -> Self::Storage<'run> {}
        fn store<'run>(_: &mut (), _: ()) {}
        async fn receive<'borrow, 'run, const ROLE: u8>(
            _: &mut EndpointBorrow<'borrow, 'run, ROLE>,
        ) -> Result<(), ExchangeError> {
            Ok(())
        }
    }
    impl<const LABEL: u8> Close for hibana::g::Msg<LABEL, ()> {
        type Value<'run> = ();
        type Storage<'run> = ();
        fn empty<'run>() -> Self::Storage<'run> {}
        fn store<'run>(_: &mut (), _: ()) {}
        async fn receive<'borrow, 'run, const ROLE: u8>(
            endpoint: &mut EndpointBorrow<'borrow, 'run, ROLE>,
        ) -> Result<(), ExchangeError> {
            endpoint.recv::<Self>().await?;
            Ok(())
        }
    }
    impl<'schema, const LABEL: u8, const RESOURCE: u8> Close
        for hibana::g::Msg<LABEL, Endpoint<'schema, RESOURCE>>
    {
        type Value<'run> = Endpoint<'run, RESOURCE>;
        type Storage<'run> = Option<Endpoint<'run, RESOURCE>>;
        fn empty<'run>() -> Self::Storage<'run> {
            None
        }
        fn store<'run>(storage: &mut Self::Storage<'run>, value: Self::Value<'run>) {
            *storage = Some(value);
        }
        async fn receive<'borrow, 'run, const ROLE: u8>(
            endpoint: &mut EndpointBorrow<'borrow, 'run, ROLE>,
        ) -> Result<Self::Value<'run>, ExchangeError> {
            Ok(endpoint
                .recv::<hibana::g::Msg<LABEL, Endpoint<RESOURCE>>>()
                .await?)
        }
    }
    pub trait Mounted {
        fn peers(&mut self) -> (impl EndpointPeers, impl Fn(u8) -> bool);
        fn contains_fd(&self, fd: u8) -> bool;
        fn initialize(&self, bindings: &mut FdBindingTable);
        fn contains_path(&self, path: &[u8]) -> bool;
        fn selected(&self, request: &WasiImportRequest<'_>) -> bool;
        fn exchange<P: EndpointPeers>(
            &mut self,
            pending: WasiImportPending<'_, '_>,
            peers: &mut P,
        ) -> impl core::future::Future<Output = Result<(), ExchangeError>>;
    }
    impl Mounted for () {
        fn peers(&mut self) -> (impl EndpointPeers, impl Fn(u8) -> bool) {
            ((), |_| false)
        }
        fn initialize(&self, _: &mut FdBindingTable) {}
        fn contains_fd(&self, _: u8) -> bool {
            false
        }
        fn contains_path(&self, _: &[u8]) -> bool {
            false
        }
        fn selected(&self, _: &WasiImportRequest<'_>) -> bool {
            false
        }
        async fn exchange<P: EndpointPeers>(
            &mut self,
            _: WasiImportPending<'_, '_>,
            _: &mut P,
        ) -> Result<(), ExchangeError> {
            unreachable!("selected mounted file must exist")
        }
    }
    impl<'run, const R: u8, O: Objects<'run>, Tail: Mounted> Mounted
        for (ChoreoFsFile<'run, R, O>, Tail)
    {
        fn peers(&mut self) -> (impl EndpointPeers, impl Fn(u8) -> bool) {
            let (tail, reserved) = self.1.peers();
            let (objects, contains) = self.0.objects.peers();
            (((&mut self.0.endpoint, objects), tail), move |fd| {
                contains(fd) || reserved(fd)
            })
        }
        fn initialize(&self, bindings: &mut FdBindingTable) {
            self.1.initialize(bindings);
            self.0.objects.initialize(bindings);
        }
        fn contains_fd(&self, fd: u8) -> bool {
            self.0.objects.contains_fd(fd) || self.1.contains_fd(fd)
        }
        fn contains_path(&self, path: &[u8]) -> bool {
            self.0.objects.contains_path(path) || self.1.contains_path(path)
        }
        fn selected(&self, request: &WasiImportRequest<'_>) -> bool {
            self.0.objects.selected(request) || self.1.selected(request)
        }
        async fn exchange<P: EndpointPeers>(
            &mut self,
            pending: WasiImportPending<'_, '_>,
            peers: &mut P,
        ) -> Result<(), ExchangeError> {
            if self.0.objects.selected(&pending.request()?) {
                let (tail, _) = self.1.peers();
                self.0
                    .objects
                    .exchange(pending, &mut self.0.endpoint, &mut (peers, tail))
                    .await
            } else {
                let (objects, _) = self.0.objects.peers();
                self.1
                    .exchange(pending, &mut (peers, (&mut self.0.endpoint, objects)))
                    .await
            }
        }
    }

    pub trait Objects<'run> {
        fn validate(&self, mounted: &impl Mounted) -> Result<(), ExchangeError>;
        fn peers(&mut self) -> (impl EndpointPeers, impl Fn(u8) -> bool);
        fn contains_fd(&self, fd: u8) -> bool;
        fn contains_path(&self, path: &[u8]) -> bool;
        fn initialize(&self, bindings: &mut FdBindingTable);
        fn selected(&self, request: &WasiImportRequest<'_>) -> bool;
        fn exchange<const ROLE: u8, P: EndpointPeers>(
            &mut self,
            pending: WasiImportPending<'_, '_>,
            endpoint: &mut Endpoint<'run, ROLE>,
            peers: &mut P,
        ) -> impl core::future::Future<Output = Result<(), ExchangeError>>;
    }
    impl<'run> Objects<'run> for () {
        fn validate(&self, _: &impl Mounted) -> Result<(), ExchangeError> {
            Ok(())
        }
        fn peers(&mut self) -> (impl EndpointPeers, impl Fn(u8) -> bool) {
            ((), |_| false)
        }
        fn contains_fd(&self, _: u8) -> bool {
            false
        }
        fn contains_path(&self, _: &[u8]) -> bool {
            false
        }
        fn initialize(&self, _: &mut FdBindingTable) {}
        fn selected(&self, _: &WasiImportRequest<'_>) -> bool {
            false
        }
        async fn exchange<const ROLE: u8, P: EndpointPeers>(
            &mut self,
            _: WasiImportPending<'_, '_>,
            _: &mut Endpoint<'run, ROLE>,
            _: &mut P,
        ) -> Result<(), ExchangeError> {
            unreachable!("selected file object must exist")
        }
    }
    impl<'run, C: ChoreoFsClose, R: ChoreoFsRead, W: sealed::Write, Tail: Objects<'run>>
        Objects<'run> for (Object<'_, 'run, C, R, W>, Tail)
    {
        fn validate(&self, mounted: &impl Mounted) -> Result<(), ExchangeError> {
            if !canonical(self.0.path) {
                return Err(ExchangeError::InvalidFilePath);
            }
            if self.0.fd <= 3
                || mounted.contains_fd(self.0.fd)
                || mounted.contains_path(self.0.path)
                || self.1.contains_fd(self.0.fd)
                || self.1.contains_path(self.0.path)
            {
                return Err(ExchangeError::DuplicateFileBinding { fd: self.0.fd });
            }
            self.1.validate(mounted)
        }
        fn peers(&mut self) -> (impl EndpointPeers, impl Fn(u8) -> bool) {
            let (tail, reserved) = self.1.peers();
            let fd = self.0.fd;
            ((&mut self.0.receipt, tail), move |candidate| {
                candidate == fd || reserved(candidate)
            })
        }
        fn contains_fd(&self, fd: u8) -> bool {
            self.0.fd == fd || self.1.contains_fd(fd)
        }
        fn contains_path(&self, path: &[u8]) -> bool {
            self.0.path == path || self.1.contains_path(path)
        }
        fn initialize(&self, bindings: &mut FdBindingTable) {
            self.1.initialize(bindings);
            bindings.bind_fd(self.0.fd, self.0.binding, 0);
        }
        fn selected(&self, request: &WasiImportRequest<'_>) -> bool {
            matches_file(&self.0, request) || self.1.selected(request)
        }
        async fn exchange<const ROLE: u8, P: EndpointPeers>(
            &mut self,
            pending: WasiImportPending<'_, '_>,
            endpoint: &mut Endpoint<'run, ROLE>,
            peers: &mut P,
        ) -> Result<(), ExchangeError> {
            if matches_file(&self.0, &pending.request()?) {
                let receipt = {
                    let (tail, _) = self.1.peers();
                    let mut peers = (peers, (tail, &mut self.0.receipt));
                    let mut endpoint = endpoint.borrow(&mut peers);
                    forward::<ROLE, C, R, W>(
                        pending,
                        &mut endpoint,
                        Some(self.0.fd),
                        |_| false,
                        &mut self.0.incoming,
                        &mut self.0.outgoing,
                    )
                    .await?
                };
                if let Some(value) = receipt {
                    C::store(&mut self.0.receipt, value);
                }
                Ok(())
            } else {
                self.1
                    .exchange(pending, endpoint, &mut (peers, &mut self.0.receipt))
                    .await
            }
        }
    }
    pub trait Bindings {
        fn initial_bindings(&self) -> FdBindingTable;
        fn exchange(
            &mut self,
            pending: WasiImportPending<'_, '_>,
        ) -> impl core::future::Future<Output = Result<(), ExchangeError>>;
        fn grow(
            &mut self,
            pending: WasiMemoryGrowPending<'_, '_>,
        ) -> impl core::future::Future<Output = Result<(), ExchangeError>>;
    }
    impl<const ROOT: u8, Files: Mounted> Bindings for ChoreoFsFiles<'_, ROOT, Files> {
        fn initial_bindings(&self) -> FdBindingTable {
            let mut bindings = FdBindingTable::empty();
            bindings.bind_fd(0, protocol::FdBinding::read(protocol::FdReadRow::Base), 0);
            for fd in [1, 2] {
                bindings.bind_fd(
                    fd,
                    protocol::FdBinding::write(protocol::FdWriteRow::Base),
                    0,
                );
            }
            bindings.bind_fd(
                3,
                protocol::FdBinding::readdir(protocol::FdReaddirRow::Base),
                0,
            );
            self.files.initialize(&mut bindings);
            bindings
        }
        async fn exchange(
            &mut self,
            pending: WasiImportPending<'_, '_>,
        ) -> Result<(), ExchangeError> {
            let request = match pending.request() {
                Ok(request) => request,
                Err(error) => return pending.refuse(error),
            };
            if self.files.selected(&request) {
                self.files.exchange(pending, &mut self.root).await
            } else {
                let (mut peers, reserved) = self.files.peers();
                let mut endpoint = self.root.borrow(&mut peers);
                forward::<ROOT, (), (), ()>(
                    pending,
                    &mut endpoint,
                    None,
                    reserved,
                    &mut (),
                    &mut (),
                )
                .await
                .map(|_| ())
            }
        }
        async fn grow(
            &mut self,
            pending: WasiMemoryGrowPending<'_, '_>,
        ) -> Result<(), ExchangeError> {
            let (mut peers, _) = self.files.peers();
            let mut endpoint = self.root.borrow(&mut peers);
            endpoint
                .send::<protocol::MemoryGrowReqMsg>(&pending.request())
                .await?;
            let response = endpoint.recv::<protocol::MemoryGrowRetMsg>().await?;
            pending.complete(response)?;
            Ok(())
        }
    }
    fn matches_file<C: ChoreoFsClose, Read: ChoreoFsRead, Write: sealed::Write>(
        file: &Object<'_, '_, C, Read, Write>,
        request: &WasiImportRequest<'_>,
    ) -> bool {
        match request {
            WasiImportRequest::PathOpen(r) => normalized(r.0.path()) == file.path,
            WasiImportRequest::PathFilestatGet(r) => normalized(r.0.path()) == file.path,
            WasiImportRequest::FdWrite(r) => r.0.fd() == file.fd,
            WasiImportRequest::FdWriteObject(r) => r.0.fd() == file.fd,
            WasiImportRequest::FdRead(r) => r.0.fd() == file.fd,
            WasiImportRequest::FdReaddir(r) => r.0.fd() == file.fd,
            WasiImportRequest::FdPrestatGet(r) => r.0.fd() == file.fd,
            WasiImportRequest::FdPrestatDirName(r) => r.0.fd() == file.fd,
            WasiImportRequest::FdFilestatGet(r) => r.0.fd() == file.fd,
            WasiImportRequest::FdFdstatGet(r) => r.0.fd() == file.fd,
            WasiImportRequest::FdClose(r) => r.0.fd() == file.fd,
            WasiImportRequest::FdCloseObject(r) => r.0.fd() == file.fd,
            _ => false,
        }
    }
}

async fn forward<
    'borrow,
    'run,
    const ROLE: u8,
    Close: ChoreoFsClose,
    Read: ChoreoFsRead,
    Write: sealed::Write,
>(
    mut pending: WasiImportPending<'_, '_>,
    endpoint: &mut EndpointBorrow<'borrow, 'run, ROLE>,
    file_fd: Option<u8>,
    reserved: impl Fn(u8) -> bool,
    incoming: &mut Read::Storage<'_>,
    outgoing: &mut Write::Storage<'_>,
) -> Result<Option<Close::Value<'run>>, ExchangeError> {
    match pending.request()? {
        WasiImportRequest::FdWrite(request) => {
            if let Err(error) = endpoint.send::<protocol::FdWriteReqMsg>(&request).await {
                pending.refuse(error.into())?;
                return Ok(None);
            }
            let completion = endpoint.recv::<protocol::FdWriteRetMsg>().await?;
            pending.complete(WasiImportCompletion::FdWrite(completion))?;
        }
        WasiImportRequest::FdWriteObject(request) => {
            if !Write::prepare(outgoing, request.0) {
                pending.complete(WasiImportCompletion::FdWriteObject(
                    protocol::FdWriteDoneRet(protocol::FdWriteDone::new_with_errno(
                        request.0.fd(),
                        0,
                        51,
                    )),
                ))?;
                return Ok(None);
            }
            if let Err(error) = endpoint
                .send::<protocol::FdWriteObjectReqMsg>(&request)
                .await
            {
                pending.refuse(error.into())?;
                return Ok(None);
            }
            let completion = endpoint.recv::<protocol::FdWriteObjectRetMsg>().await?;
            Write::written(outgoing, request.0, completion.0)?;
            pending.complete(WasiImportCompletion::FdWriteObject(completion))?;
        }
        WasiImportRequest::FdRead(request) => {
            let flags = pending.fd_flags(request.0.fd());
            let read = {
                let mut read = core::pin::pin!(Read::read(incoming, endpoint, (request.0, flags)));
                core::future::poll_fn(|cx| {
                    use core::task::Poll;
                    match read.as_mut().poll(cx) {
                        Poll::Ready(result) => Poll::Ready(Some(result)),
                        Poll::Pending => pending.read_interrupt.as_mut().poll(cx).map(|()| None),
                    }
                })
                .await
            };
            let Some(read) = read else {
                let cancelled = protocol::FdReadDone::new_with_errno(request.0.fd(), &[], 11)?;
                pending.complete(WasiImportCompletion::FdRead(protocol::FdReadDoneRet(
                    cancelled,
                )))?;
                return Ok(None);
            };
            match read {
                Ok(Some(completion)) => {
                    pending.complete(WasiImportCompletion::FdRead(completion))?;
                    return Ok(None);
                }
                Ok(None) => (),
                Err(error) => {
                    pending.refuse(error)?;
                    return Ok(None);
                }
            }
            if let Err(error) = endpoint.send::<protocol::FdReadReqMsg>(&request).await {
                pending.refuse(error.into())?;
                return Ok(None);
            }
            let completion = endpoint.recv::<protocol::FdReadRetMsg>().await?;
            pending.complete(WasiImportCompletion::FdRead(completion))?;
        }
        WasiImportRequest::FdReaddir(request) => {
            if let Err(error) = endpoint.send::<protocol::FdReaddirReqMsg>(&request).await {
                pending.refuse(error.into())?;
                return Ok(None);
            }
            let completion = endpoint.recv::<protocol::FdReaddirRetMsg>().await?;
            pending.complete(WasiImportCompletion::FdReaddir(completion))?;
        }
        WasiImportRequest::PathOpen(request) => {
            if let Err(error) = endpoint.send::<protocol::PathOpenReqMsg>(&request).await {
                pending.refuse(error.into())?;
                return Ok(None);
            }
            let completion = endpoint.recv::<protocol::PathOpenRetMsg>().await?;
            if completion.0.errno() == 0 {
                let fd = completion.0.fd();
                if let Some(expected_fd) = file_fd {
                    expect_fd(WasiImport::PathOpen, expected_fd, fd)?;
                } else if reserved(fd) {
                    return Err(ExchangeError::ReservedFileDescriptor(fd));
                }
                Read::open(incoming);
                Write::open(outgoing, request.0);
            }
            pending.complete(WasiImportCompletion::PathOpen(completion))?;
        }
        WasiImportRequest::FdPrestatGet(request) => {
            if let Err(error) = endpoint
                .send::<protocol::FdPrestatGetReqMsg>(&request)
                .await
            {
                pending.refuse(error.into())?;
                return Ok(None);
            }
            let completion = endpoint.recv::<protocol::FdPrestatGetRetMsg>().await?;
            pending.complete(WasiImportCompletion::FdPrestatGet(completion))?;
        }
        WasiImportRequest::FdPrestatDirName(request) => {
            if let Err(error) = endpoint
                .send::<protocol::FdPrestatDirNameReqMsg>(&request)
                .await
            {
                pending.refuse(error.into())?;
                return Ok(None);
            }
            let completion = endpoint.recv::<protocol::FdPrestatDirNameRetMsg>().await?;
            pending.complete(WasiImportCompletion::FdPrestatDirName(completion))?;
        }
        WasiImportRequest::FdFilestatGet(request) => {
            if let Err(error) = endpoint
                .send::<protocol::FdFilestatGetReqMsg>(&request)
                .await
            {
                pending.refuse(error.into())?;
                return Ok(None);
            }
            let completion = endpoint.recv::<protocol::FdFilestatGetRetMsg>().await?;
            pending.complete(WasiImportCompletion::FdFilestatGet(completion))?;
        }
        WasiImportRequest::ArgsSizesGet(request) => {
            if let Err(error) = endpoint
                .send::<protocol::ArgsSizesGetReqMsg>(&request)
                .await
            {
                pending.refuse(error.into())?;
                return Ok(None);
            }
            let completion = endpoint.recv::<protocol::ArgsSizesGetRetMsg>().await?;
            pending.complete(WasiImportCompletion::ArgsSizesGet(completion))?;
        }
        WasiImportRequest::ArgsGet(request) => {
            if let Err(error) = endpoint.send::<protocol::ArgsGetReqMsg>(&request).await {
                pending.refuse(error.into())?;
                return Ok(None);
            }
            let completion = endpoint.recv::<protocol::ArgsGetRetMsg>().await?;
            pending.complete(WasiImportCompletion::ArgsGet(completion))?;
        }
        WasiImportRequest::EnvironSizesGet(request) => {
            if let Err(error) = endpoint
                .send::<protocol::EnvironSizesGetReqMsg>(&request)
                .await
            {
                pending.refuse(error.into())?;
                return Ok(None);
            }
            let completion = endpoint.recv::<protocol::EnvironSizesGetRetMsg>().await?;
            pending.complete(WasiImportCompletion::EnvironSizesGet(completion))?;
        }
        WasiImportRequest::EnvironGet(request) => {
            if let Err(error) = endpoint.send::<protocol::EnvironGetReqMsg>(&request).await {
                pending.refuse(error.into())?;
                return Ok(None);
            }
            let completion = endpoint.recv::<protocol::EnvironGetRetMsg>().await?;
            pending.complete(WasiImportCompletion::EnvironGet(completion))?;
        }
        WasiImportRequest::FdFdstatGet(request) => {
            if let Err(error) = endpoint.send::<protocol::FdFdstatGetReqMsg>(&request).await {
                pending.refuse(error.into())?;
                return Ok(None);
            }
            let completion = endpoint.recv::<protocol::FdFdstatGetRetMsg>().await?;
            pending.complete(WasiImportCompletion::FdFdstatGet(completion))?;
        }
        WasiImportRequest::PathFilestatGet(request) => {
            if let Err(error) = endpoint
                .send::<protocol::PathFilestatGetReqMsg>(&request)
                .await
            {
                pending.refuse(error.into())?;
                return Ok(None);
            }
            let completion = endpoint.recv::<protocol::PathFilestatGetRetMsg>().await?;
            pending.complete(WasiImportCompletion::PathFilestatGet(completion))?;
        }
        WasiImportRequest::FdClose(request) => {
            if let Err(error) = endpoint.send::<protocol::FdCloseReqMsg>(&request).await {
                pending.refuse(error.into())?;
                return Ok(None);
            }
            let completion = endpoint.recv::<protocol::FdCloseRetMsg>().await?;
            pending.complete(WasiImportCompletion::FdClose(completion))?;
        }
        WasiImportRequest::FdCloseObject(request) => {
            match Write::close(outgoing, endpoint, request.0.fd()).await {
                Ok(Some(completion)) => {
                    let receipt = if completion.0.errno() == 0 {
                        Some(Close::receive(endpoint).await?)
                    } else {
                        None
                    };
                    pending.complete(WasiImportCompletion::FdCloseObject(completion))?;
                    return Ok(receipt);
                }
                Ok(None) => (),
                Err(error) => {
                    pending.refuse(error)?;
                    return Ok(None);
                }
            }
            if let Err(error) = endpoint
                .send::<protocol::FdCloseObjectReqMsg>(&request)
                .await
            {
                pending.refuse(error.into())?;
                return Ok(None);
            }
            let reply = endpoint.offer().await?;
            let (completion, receipt) = match reply.label() {
                protocol::LABEL_WASI_FD_CLOSE_OBJECT_RET => {
                    let completion = reply.recv::<protocol::FdCloseObjectRetMsg>().await?;
                    let receipt = Close::receive(endpoint).await?;
                    (completion, Some(receipt))
                }
                protocol::LABEL_WASI_FD_CLOSE_REJECTED => (
                    reply
                        .recv::<protocol::FdCloseRejectedRetMsg>()
                        .await?
                        .completion(),
                    None,
                ),
                _ => {
                    return Err(ExchangeError::CompletionMismatch {
                        pending: WasiImport::FdCloseObject,
                        completion: WasiImport::FdClose,
                    });
                }
            };
            pending.complete(WasiImportCompletion::FdCloseObject(completion))?;
            return Ok(receipt);
        }
        WasiImportRequest::ClockResGet(request) => {
            if let Err(error) = endpoint.send::<protocol::ClockResGetReqMsg>(&request).await {
                pending.refuse(error.into())?;
                return Ok(None);
            }
            let completion = endpoint.recv::<protocol::ClockResGetRetMsg>().await?;
            pending.complete(WasiImportCompletion::ClockResGet(completion))?;
        }
        WasiImportRequest::ClockTimeGet(request) => {
            if let Err(error) = endpoint
                .send::<protocol::ClockTimeGetReqMsg>(&request)
                .await
            {
                pending.refuse(error.into())?;
                return Ok(None);
            }
            let completion = endpoint.recv::<protocol::ClockTimeGetRetMsg>().await?;
            pending.complete(WasiImportCompletion::ClockTimeGet(completion))?;
        }
        WasiImportRequest::PollOneoff(request) => {
            if let Err(error) = endpoint.send::<protocol::PollOneoffReqMsg>(&request).await {
                pending.refuse(error.into())?;
                return Ok(None);
            }
            let completion = endpoint.recv::<protocol::PollOneoffRetMsg>().await?;
            pending.complete(WasiImportCompletion::PollOneoff(completion))?;
        }
        WasiImportRequest::RandomGet(request) => {
            if let Err(error) = endpoint.send::<protocol::RandomGetReqMsg>(&request).await {
                pending.refuse(error.into())?;
                return Ok(None);
            }
            let completion = endpoint.recv::<protocol::RandomGetRetMsg>().await?;
            pending.complete(WasiImportCompletion::RandomGet(completion))?;
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests;
