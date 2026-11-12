//! Drive ordinary WASI imports through their Endpoint; retain affine close calls.
use super::*;
use hibana::{
    ParallelEndpoint,
    g::Msg,
    runtime::wire::{WireEncode, WirePayload},
};

/// Owned materialization of one fd-close reply. Paths and argument bytes may be
/// integration-owned data; the library needs only the actual WASI completion.
pub trait FileReply: WireEncode + for<'frame> WirePayload<Decoded<'frame> = Self> {
    fn completion(&self) -> protocol::FdClosedRet;
}

impl FileReply for protocol::FdClosedRet {
    fn completion(&self) -> protocol::FdClosedRet {
        *self
    }
}

/// A real guest close and its materialized host reply, or the guest's final exit.
/// The pending call retains the original guest borrow until completion.
pub enum FileBoundary<'guest, 'module, P> {
    Closed {
        pending: WasiImportPending<'guest, 'module>,
        file: P,
    },
    Exit(Exit),
}

impl<'module> HibanaWasiGuest<'module> {
    /// Advance ordinary imports through the projected parallel I/O fragment. A close is
    /// returned before the syscall completes, so the localside can perform its
    /// resource operations and choose the actual errno before resuming the guest.
    ///
    /// `P` is the choreography's owned fd-close reply payload. Its decoder must return
    /// owned data, allowing the I/O endpoint to be reused while the guest call
    /// remains pending. This function allocates no storage or protocol state.
    /// Only closes of `fd` are returned; other closes use their actual host reply.
    /// Cancelling or dropping an incomplete call does not undo accepted I/O.
    /// The guest retains its pending import and refuses execution or replay.
    ///
    /// ```compile_fail,E0499
    /// use hibana::ParallelEndpoint;
    /// use hibana_wasip1_runtime::{HibanaWasiGuest, FileBoundary, WasiImportCompletion, protocol};
    /// use hibana_wasip1_runtime::exchange::ExchangeError;
    /// async fn resume_before_completion(guest: &mut HibanaWasiGuest,
    ///     io: &mut ParallelEndpoint<0>) -> Result<(), ExchangeError> {
    ///     if let FileBoundary::Closed { pending, file } =
    ///         guest.next_file::<protocol::FdClosedRet, 0>(io, 4).await? {
    ///         guest.resume_wasi_boundary(protocol::BudgetRun::new(0, 0, 100))?;
    ///         pending.complete(WasiImportCompletion::FdClose(file))?;
    ///     }
    ///     Ok(())
    /// }
    /// ```
    pub async fn next_file<'guest, P, const ROLE: u8>(
        &'guest mut self,
        endpoint: &mut ParallelEndpoint<'_, '_, ROLE>,
        fd: u8,
    ) -> Result<FileBoundary<'guest, 'module, P>, ExchangeError>
    where
        P: FileReply,
    {
        let mut fuel_id = 0u16;
        let (call, file) = loop {
            match self
                .guest
                .resume(protocol::BudgetRun::new(fuel_id, 0, 100_000))?
            {
                Event::Call(call) => {
                    let pending = WasiImportPending { call, guest: self };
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
                            let completion =
                                endpoint.recv::<protocol::FdWriteObjectRetMsg>().await?;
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
                            pending.complete(WasiImportCompletion::PathOpen(completion))?;
                        }
                        WasiImportRequest::FdPrestatGet(request) => {
                            endpoint
                                .send::<protocol::FdPrestatGetReqMsg>(&request)
                                .await?;
                            let completion =
                                endpoint.recv::<protocol::FdPrestatGetRetMsg>().await?;
                            pending.complete(WasiImportCompletion::FdPrestatGet(completion))?;
                        }
                        WasiImportRequest::FdPrestatDirName(request) => {
                            endpoint
                                .send::<protocol::FdPrestatDirNameReqMsg>(&request)
                                .await?;
                            let completion =
                                endpoint.recv::<protocol::FdPrestatDirNameRetMsg>().await?;
                            pending.complete(WasiImportCompletion::FdPrestatDirName(completion))?;
                        }
                        WasiImportRequest::FdFilestatGet(request) => {
                            endpoint
                                .send::<protocol::FdFilestatGetReqMsg>(&request)
                                .await?;
                            let completion =
                                endpoint.recv::<protocol::FdFilestatGetRetMsg>().await?;
                            pending.complete(WasiImportCompletion::FdFilestatGet(completion))?;
                        }
                        WasiImportRequest::ArgsSizesGet(request) => {
                            endpoint
                                .send::<protocol::ArgsSizesGetReqMsg>(&request)
                                .await?;
                            let completion =
                                endpoint.recv::<protocol::ArgsSizesGetRetMsg>().await?;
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
                            let completion =
                                endpoint.recv::<protocol::EnvironSizesGetRetMsg>().await?;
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
                            let completion =
                                endpoint.recv::<protocol::PathFilestatGetRetMsg>().await?;
                            pending.complete(WasiImportCompletion::PathFilestatGet(completion))?;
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
                            let completion =
                                endpoint.recv::<protocol::ClockTimeGetRetMsg>().await?;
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
                        WasiImportRequest::FdClose(request) => {
                            endpoint.send::<protocol::FdCloseReqMsg>(&request).await?;
                            let file = endpoint
                                .recv::<Msg<{ protocol::LABEL_WASI_FD_CLOSE_RET }, P>>()
                                .await?;
                            let completion = file.completion();
                            if completion.0.fd() != request.0.fd() {
                                return Err(ExchangeError::ReturnFdMismatch {
                                    import: WasiImport::FdClose,
                                    expected_fd: request.0.fd(),
                                    actual_fd: completion.0.fd(),
                                });
                            }
                            if request.0.fd() != fd {
                                pending.complete(WasiImportCompletion::FdClose(completion))?;
                                continue;
                            }
                            // Only owned call data escapes this iteration. Reborrow
                            // the same guest once, after leaving the forwarding loop.
                            let WasiImportPending { call, .. } = pending;
                            break (call, file);
                        }
                    }
                }
                Event::MemoryGrowPending(pending) => {
                    let pending = WasiMemoryGrowPending {
                        guest: self,
                        pending,
                    };
                    endpoint
                        .send::<protocol::MemoryGrowReqMsg>(&pending.request())
                        .await?;
                    let response = endpoint.recv::<protocol::MemoryGrowRetMsg>().await?;
                    pending.complete(response)?;
                }
                Event::BudgetExpired(_) => {
                    fuel_id = fuel_id.wrapping_add(1);
                    hibana_runtime::yield_now().await;
                }
                Event::Exit(exit) => return Ok(FileBoundary::Exit(exit)),
            }
        };
        Ok(FileBoundary::Closed {
            pending: WasiImportPending { call, guest: self },
            file,
        })
    }
}

#[cfg(test)]
mod tests;
