//! Files bind path/fd data to real Endpoint values before interpreter execution.
use super::*;
use crate::choreofs::ChoreoFsObject;
use hibana::Endpoint;

/// A mounted file owns the actual protocol view used for every operation on it.
/// It cannot be cloned, rebound or completed with a caller-supplied reply.
pub struct ChoreoFsFile<'path, 'run, const ROLE: u8> {
    path: &'path [u8],
    fd: u8,
    binding: FdBinding,
    endpoint: Endpoint<'run, ROLE>,
}

impl<'run, const ROLE: u8> ChoreoFsFile<'_, 'run, ROLE> {
    pub fn into_endpoint(self) -> Endpoint<'run, ROLE> {
        self.endpoint
    }
}

/// Caller-owned filesystem bindings. `root` owns process I/O and unmounted
/// directory entries; each mounted file owns a separate real Endpoint.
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
    pub fn file<'path, const ROLE: u8>(
        self,
        object: ChoreoFsObject<'path>,
        endpoint: Endpoint<'run, ROLE>,
    ) -> Result<ChoreoFsFiles<'run, ROOT, (ChoreoFsFile<'path, 'run, ROLE>, Files)>, ExchangeError>
    {
        let path = object.path();
        let fd = object.fd().fd();
        if !canonical(path) {
            return Err(ExchangeError::InvalidFilePath);
        }
        if fd <= 3 || self.files.contains_fd(fd) || self.files.contains_path(path) {
            return Err(ExchangeError::DuplicateFileBinding { fd });
        }
        Ok(ChoreoFsFiles {
            root: self.root,
            files: (
                ChoreoFsFile {
                    path,
                    fd,
                    binding: object.initial_binding(),
                    endpoint,
                },
                self.files,
            ),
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
/// use hibana::Endpoint;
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
        let files = self
            .files
            .as_mut()
            .ok_or(ExchangeError::GuestFilesConsumed)?;
        let mut fuel_id = 0u16;
        loop {
            match self
                .machine
                .resume_wasi_boundary(protocol::BudgetRun::new(fuel_id, 0, 100_000))?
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
    pub trait Mounted {
        fn contains_fd(&self, fd: u8) -> bool;
        fn initialize(&self, bindings: &mut FdBindingTable);
        fn contains_path(&self, path: &[u8]) -> bool;
        fn selected(&self, request: &WasiImportRequest<'_>) -> bool;
        fn exchange(
            &mut self,
            pending: WasiImportPending<'_, '_>,
        ) -> impl core::future::Future<Output = Result<(), ExchangeError>>;
    }
    impl Mounted for () {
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
        async fn exchange(&mut self, _: WasiImportPending<'_, '_>) -> Result<(), ExchangeError> {
            unreachable!("selected mounted file must exist")
        }
    }
    impl<const R: u8, Tail: Mounted> Mounted for (ChoreoFsFile<'_, '_, R>, Tail) {
        fn initialize(&self, bindings: &mut FdBindingTable) {
            self.1.initialize(bindings);
            bindings.bind_fd(self.0.fd, self.0.binding);
        }
        fn contains_fd(&self, fd: u8) -> bool {
            self.0.fd == fd || self.1.contains_fd(fd)
        }
        fn contains_path(&self, path: &[u8]) -> bool {
            self.0.path == path || self.1.contains_path(path)
        }
        fn selected(&self, request: &WasiImportRequest<'_>) -> bool {
            matches_file(&self.0, request) || self.1.selected(request)
        }
        async fn exchange(
            &mut self,
            pending: WasiImportPending<'_, '_>,
        ) -> Result<(), ExchangeError> {
            if matches_file(&self.0, &pending.request()?) {
                forward(pending, &mut self.0.endpoint, Some(self.0.fd), |_| false).await
            } else {
                self.1.exchange(pending).await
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
            bindings.bind_fd(0, protocol::FdBinding::read(protocol::FdReadRow::Base));
            for fd in [1, 2] {
                bindings.bind_fd(fd, protocol::FdBinding::write(protocol::FdWriteRow::Base));
            }
            bindings.bind_fd(
                3,
                protocol::FdBinding::readdir(protocol::FdReaddirRow::Base),
            );
            self.files.initialize(&mut bindings);
            bindings
        }
        async fn exchange(
            &mut self,
            pending: WasiImportPending<'_, '_>,
        ) -> Result<(), ExchangeError> {
            if self.files.selected(&pending.request()?) {
                self.files.exchange(pending).await
            } else {
                let files = &self.files;
                forward(pending, &mut self.root, None, |fd| files.contains_fd(fd)).await
            }
        }
        async fn grow(
            &mut self,
            pending: WasiMemoryGrowPending<'_, '_>,
        ) -> Result<(), ExchangeError> {
            self.root
                .send::<protocol::MemoryGrowReqMsg>(&pending.request())
                .await?;
            let response = self.root.recv::<protocol::MemoryGrowRetMsg>().await?;
            pending.complete(response)?;
            Ok(())
        }
    }
    fn matches_file<const R: u8>(
        file: &ChoreoFsFile<'_, '_, R>,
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

async fn forward<const ROLE: u8>(
    pending: WasiImportPending<'_, '_>,
    endpoint: &mut Endpoint<'_, ROLE>,
    file_fd: Option<u8>,
    reserved: impl Fn(u8) -> bool,
) -> Result<(), ExchangeError> {
    match pending.request()? {
        WasiImportRequest::FdWrite(request) => {
            endpoint.send::<protocol::FdWriteReqMsg>(&request).await?;
            let completion = endpoint.recv::<protocol::FdWriteRetMsg>().await?;
            pending.complete(WasiImportCompletion::FdWrite(completion))?;
        }
        WasiImportRequest::FdWriteObject(request) => {
            endpoint
                .send::<protocol::FdWriteObjectReqMsg>(&request)
                .await?;
            let completion = endpoint.recv::<protocol::FdWriteObjectRetMsg>().await?;
            pending.complete(WasiImportCompletion::FdWriteObject(completion))?;
        }
        WasiImportRequest::FdRead(request) => {
            endpoint.send::<protocol::FdReadReqMsg>(&request).await?;
            let completion = endpoint.recv::<protocol::FdReadRetMsg>().await?;
            pending.complete(WasiImportCompletion::FdRead(completion))?;
        }
        WasiImportRequest::FdReaddir(request) => {
            endpoint.send::<protocol::FdReaddirReqMsg>(&request).await?;
            let completion = endpoint.recv::<protocol::FdReaddirRetMsg>().await?;
            pending.complete(WasiImportCompletion::FdReaddir(completion))?;
        }
        WasiImportRequest::PathOpen(request) => {
            endpoint.send::<protocol::PathOpenReqMsg>(&request).await?;
            let completion = endpoint.recv::<protocol::PathOpenRetMsg>().await?;
            if completion.0.errno() == 0 {
                let fd = completion.0.fd();
                if let Some(expected_fd) = file_fd {
                    expect_fd(WasiImport::PathOpen, expected_fd, fd)?;
                } else if reserved(fd) {
                    return Err(ExchangeError::ReservedFileDescriptor(fd));
                }
            }
            pending.complete(WasiImportCompletion::PathOpen(completion))?;
        }
        WasiImportRequest::FdPrestatGet(request) => {
            endpoint
                .send::<protocol::FdPrestatGetReqMsg>(&request)
                .await?;
            let completion = endpoint.recv::<protocol::FdPrestatGetRetMsg>().await?;
            pending.complete(WasiImportCompletion::FdPrestatGet(completion))?;
        }
        WasiImportRequest::FdPrestatDirName(request) => {
            endpoint
                .send::<protocol::FdPrestatDirNameReqMsg>(&request)
                .await?;
            let completion = endpoint.recv::<protocol::FdPrestatDirNameRetMsg>().await?;
            pending.complete(WasiImportCompletion::FdPrestatDirName(completion))?;
        }
        WasiImportRequest::FdFilestatGet(request) => {
            endpoint
                .send::<protocol::FdFilestatGetReqMsg>(&request)
                .await?;
            let completion = endpoint.recv::<protocol::FdFilestatGetRetMsg>().await?;
            pending.complete(WasiImportCompletion::FdFilestatGet(completion))?;
        }
        WasiImportRequest::ArgsSizesGet(request) => {
            endpoint
                .send::<protocol::ArgsSizesGetReqMsg>(&request)
                .await?;
            let completion = endpoint.recv::<protocol::ArgsSizesGetRetMsg>().await?;
            pending.complete(WasiImportCompletion::ArgsSizesGet(completion))?;
        }
        WasiImportRequest::ArgsGet(request) => {
            endpoint.send::<protocol::ArgsGetReqMsg>(&request).await?;
            let completion = endpoint.recv::<protocol::ArgsGetRetMsg>().await?;
            pending.complete(WasiImportCompletion::ArgsGet(completion))?;
        }
        WasiImportRequest::EnvironSizesGet(request) => {
            endpoint
                .send::<protocol::EnvironSizesGetReqMsg>(&request)
                .await?;
            let completion = endpoint.recv::<protocol::EnvironSizesGetRetMsg>().await?;
            pending.complete(WasiImportCompletion::EnvironSizesGet(completion))?;
        }
        WasiImportRequest::EnvironGet(request) => {
            endpoint
                .send::<protocol::EnvironGetReqMsg>(&request)
                .await?;
            let completion = endpoint.recv::<protocol::EnvironGetRetMsg>().await?;
            pending.complete(WasiImportCompletion::EnvironGet(completion))?;
        }
        WasiImportRequest::FdFdstatGet(request) => {
            endpoint
                .send::<protocol::FdFdstatGetReqMsg>(&request)
                .await?;
            let completion = endpoint.recv::<protocol::FdFdstatGetRetMsg>().await?;
            pending.complete(WasiImportCompletion::FdFdstatGet(completion))?;
        }
        WasiImportRequest::PathFilestatGet(request) => {
            endpoint
                .send::<protocol::PathFilestatGetReqMsg>(&request)
                .await?;
            let completion = endpoint.recv::<protocol::PathFilestatGetRetMsg>().await?;
            pending.complete(WasiImportCompletion::PathFilestatGet(completion))?;
        }
        WasiImportRequest::FdClose(request) => {
            endpoint.send::<protocol::FdCloseReqMsg>(&request).await?;
            let completion = endpoint.recv::<protocol::FdCloseRetMsg>().await?;
            pending.complete(WasiImportCompletion::FdClose(completion))?;
        }
        WasiImportRequest::FdCloseObject(request) => {
            if let Err(error) = endpoint
                .send::<protocol::FdCloseObjectReqMsg>(&request)
                .await
            {
                if !error.is_unavailable() {
                    return Err(error.into());
                }
                // Only a pre-admission refusal can complete locally, and it
                // can only produce a failed WASI call. No successful reply,
                // frame, progress or resource authority is fabricated.
                pending.complete(WasiImportCompletion::FdCloseObject(protocol::FdClosedRet(
                    protocol::FdClosed::new_with_errno(request.0.fd(), 2),
                )))?;
                return Ok(());
            }
            let reply = endpoint.offer().await?;
            let completion = match reply.label() {
                protocol::LABEL_WASI_FD_CLOSE_OBJECT_RET => {
                    reply.recv::<protocol::FdCloseObjectRetMsg>().await?
                }
                protocol::LABEL_WASI_FD_CLOSE_REJECTED => reply
                    .recv::<protocol::FdCloseRejectedRetMsg>()
                    .await?
                    .completion(),
                _ => {
                    return Err(ExchangeError::CompletionMismatch {
                        pending: WasiImport::FdCloseObject,
                        completion: WasiImport::FdClose,
                    });
                }
            };
            pending.complete(WasiImportCompletion::FdCloseObject(completion))?;
        }
        WasiImportRequest::ClockResGet(request) => {
            endpoint
                .send::<protocol::ClockResGetReqMsg>(&request)
                .await?;
            let completion = endpoint.recv::<protocol::ClockResGetRetMsg>().await?;
            pending.complete(WasiImportCompletion::ClockResGet(completion))?;
        }
        WasiImportRequest::ClockTimeGet(request) => {
            endpoint
                .send::<protocol::ClockTimeGetReqMsg>(&request)
                .await?;
            let completion = endpoint.recv::<protocol::ClockTimeGetRetMsg>().await?;
            pending.complete(WasiImportCompletion::ClockTimeGet(completion))?;
        }
        WasiImportRequest::PollOneoff(request) => {
            endpoint
                .send::<protocol::PollOneoffReqMsg>(&request)
                .await?;
            let completion = endpoint.recv::<protocol::PollOneoffRetMsg>().await?;
            pending.complete(WasiImportCompletion::PollOneoff(completion))?;
        }
        WasiImportRequest::RandomGet(request) => {
            endpoint.send::<protocol::RandomGetReqMsg>(&request).await?;
            let completion = endpoint.recv::<protocol::RandomGetRetMsg>().await?;
            pending.complete(WasiImportCompletion::RandomGet(completion))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
