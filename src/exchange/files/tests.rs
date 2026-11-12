use super::*;
use crate::choreofs::ChoreoFsRequest;
use hibana::{
    g,
    runtime::{
        SessionKitStorage,
        ids::SessionId,
        program::{RoleProgram, project},
    },
};
use std::{boxed::Box, task::Waker, vec, vec::Vec};
mod transport;
use transport::TransportQueue;

// The runtime still owns pin, polling and cancellation. This test clock always
// returns spuriously and bounds the finite in-process exchange, without OS I/O.
struct Clock(usize);
impl hibana_runtime::Driver for Clock {
    fn waker(&self) -> Waker {
        Waker::noop().clone()
    }
    fn wait(&mut self) {
        self.0 += 1;
        assert!(self.0 < 1000, "file exchange stopped making progress");
    }
}

fn module() -> Vec<u8> {
    let mut module = b"\0asm\x01\0\0\0".to_vec();
    fn section(module: &mut Vec<u8>, tag: u8, bytes: &[u8]) {
        assert!(bytes.len() < 128);
        module.extend_from_slice(&[tag, bytes.len() as u8]);
        module.extend_from_slice(bytes);
    }
    section(
        &mut module,
        1,
        &[3, 0x60, 1, 0x7f, 1, 0x7f, 0x60, 1, 0x7f, 0, 0x60, 0, 0],
    );
    let mut imports = vec![2];
    for (name, ty) in [(b"fd_close".as_slice(), 0), (b"proc_exit".as_slice(), 1)] {
        let namespace = b"wasi_snapshot_preview1";
        imports.push(namespace.len() as u8);
        imports.extend_from_slice(namespace);
        imports.push(name.len() as u8);
        imports.extend_from_slice(name);
        imports.extend_from_slice(&[0, ty]);
    }
    section(&mut module, 2, &imports);
    section(&mut module, 3, &[1, 2]);
    section(&mut module, 5, &[1, 0, 1]);
    section(
        &mut module,
        7,
        &[1, 6, b'_', b's', b't', b'a', b'r', b't', 0, 2],
    );
    let body = [
        0, 0x41, 3, 0x10, 0, 0x1a, 0x41, 4, 0x10, 0, 0x1a, 0x41, 0, 0x10, 1, 0x0b,
    ];
    let mut code = vec![1, body.len() as u8];
    code.extend_from_slice(&body);
    section(&mut module, 10, &code);
    module
}

#[hibana_runtime::main(Clock(0))]
#[test]
async fn ordinary_close_is_forwarded_and_the_selected_close_stays_affine()
-> Result<(), ExchangeError> {
    let module = module();
    let mut memory = vec![0; crate::GUEST_MEMORY_PAGE_SIZE];
    let mut storage = Box::new(HibanaWasiGuestStorage::uninit());
    let mut bindings = FdBindingTable::empty();
    bindings
        .bind_fd(3, protocol::FdBinding::read(protocol::FdReadRow::Base))
        .unwrap();
    bindings
        .bind_fd(4, protocol::FdBinding::write(protocol::FdWriteRow::Object))
        .unwrap();
    let guest = storage.init(&module, GuestMemory::new(&mut memory), bindings)?;
    let io_protocol = g::seq(
        g::seq(
            g::send::<0, 1, protocol::FdCloseReqMsg>(),
            g::send::<1, 0, protocol::FdCloseRetMsg>(),
        ),
        g::seq(
            g::send::<0, 1, protocol::FdCloseReqMsg>(),
            g::send::<1, 0, protocol::FdCloseRetMsg>(),
        ),
    );
    let protocol = g::par(io_protocol, g::send::<0, 1, g::Msg<233, u32>>());
    let p = project(&protocol);
    let q: RoleProgram<1> = project(&protocol);
    let queue = TransportQueue::new();
    let queue = &queue;
    let mut slab = vec![0; 1024 * 1024];
    let mut kit = SessionKitStorage::uninit();
    let rv = kit.init().rendezvous(&mut slab, queue).unwrap();
    let mut vm = rv.enter(SessionId::new(40), &p).unwrap();
    let mut io = rv.enter(SessionId::new(40), &q).unwrap();
    let [mut vm, mut control_vm] = vm.par().unwrap();
    let [mut io, mut control_io] = io.par().unwrap();
    async {
        async {
            let FileBoundary::Closed { pending, file } = guest
                .next_file::<protocol::FdClosedRet, 0>(&mut vm, 4)
                .await?
            else {
                panic!("close was skipped")
            };
            assert_eq!(file.0.fd(), 4);
            assert_eq!(file.0.errno(), 0);
            control_vm.send::<g::Msg<233, u32>>(&42).await?;
            assert_eq!(pending.guest.bindings.binding(3), None);
            assert!(pending.guest.bindings.binding(4).is_some());
            pending.complete(WasiImportCompletion::FdClose(protocol::FdClosedRet(
                protocol::FdClosed::new_with_errno(4, 8),
            )))?;
            assert!(guest.bindings.binding(4).is_some());
            let FileBoundary::Exit(exit) = guest
                .next_file::<protocol::FdClosedRet, 0>(&mut vm, 4)
                .await?
            else {
                panic!("guest did not exit")
            };
            assert_eq!(exit.status(), 0);
        };
        async {
            for expected in [3, 4] {
                let request = io.recv::<protocol::FdCloseReqMsg>().await?;
                assert_eq!(protocol::FdCloseReq::request(&request).0.fd(), expected);
                io.send::<protocol::FdCloseRetMsg>(&protocol::FdClosedRet(
                    protocol::FdClosed::new(expected),
                ))
                .await?;
            }
            assert_eq!(control_io.recv::<g::Msg<233, u32>>().await?, 42);
        };
        Ok(())
    }
    .await
}

#[hibana_runtime::main(Clock(0))]
#[test]
async fn a_wrong_materialized_fd_is_rejected_before_returning_the_file() -> Result<(), ExchangeError>
{
    let module = module();
    let mut memory = vec![0; crate::GUEST_MEMORY_PAGE_SIZE];
    let mut storage = Box::new(HibanaWasiGuestStorage::uninit());
    let guest = storage.init(
        &module,
        GuestMemory::new(&mut memory),
        FdBindingTable::empty(),
    )?;
    let io_protocol = g::seq(
        g::send::<0, 1, protocol::FdCloseReqMsg>(),
        g::send::<1, 0, protocol::FdCloseRetMsg>(),
    );
    let protocol = g::par(io_protocol, g::send::<0, 1, g::Msg<233, u32>>());
    let p = project(&protocol);
    let q: RoleProgram<1> = project(&protocol);
    let queue = TransportQueue::new();
    let queue = &queue;
    let mut slab = vec![0; 1024 * 1024];
    let mut kit = SessionKitStorage::uninit();
    let rv = kit.init().rendezvous(&mut slab, queue).unwrap();
    let mut vm = rv.enter(SessionId::new(41), &p).unwrap();
    let mut io = rv.enter(SessionId::new(41), &q).unwrap();
    let [mut vm, mut control_vm] = vm.par().unwrap();
    let [mut io, mut control_io] = io.par().unwrap();
    control_vm.send::<g::Msg<233, u32>>(&42).await?;
    assert_eq!(control_io.recv::<g::Msg<233, u32>>().await?, 42);

    async {
        async {
            let error = match guest
                .next_file::<protocol::FdClosedRet, 0>(&mut vm, 4)
                .await
            {
                Err(error) => error,
                Ok(_) => panic!("wrong fd was admitted"),
            };
            assert!(matches!(
                error,
                ExchangeError::ReturnFdMismatch {
                    expected_fd: 3,
                    actual_fd: 4,
                    ..
                }
            ));
            assert!(matches!(
                guest.resume_wasi_boundary(protocol::BudgetRun::new(0, 0, 100)),
                Err(ExchangeError::Wasm(WasmError::PendingCall))
            ));
        };
        async {
            io.recv::<protocol::FdCloseReqMsg>().await?;
            io.send::<protocol::FdCloseRetMsg>(&protocol::FdClosedRet(protocol::FdClosed::new(4)))
                .await?;
        };
        Ok(())
    }
    .await
}

#[hibana_runtime::main(Clock(0))]
#[test]
async fn cancelling_after_an_io_request_cannot_replay_the_syscall() -> Result<(), ExchangeError> {
    let module = module();
    let mut memory = vec![0; crate::GUEST_MEMORY_PAGE_SIZE];
    let mut storage = Box::new(HibanaWasiGuestStorage::uninit());
    let guest = storage.init(
        &module,
        GuestMemory::new(&mut memory),
        FdBindingTable::empty(),
    )?;
    let io_protocol = g::seq(
        g::send::<0, 1, protocol::FdCloseReqMsg>(),
        g::send::<1, 0, protocol::FdCloseRetMsg>(),
    );
    let protocol = g::par(io_protocol, g::send::<0, 1, g::Msg<233, u32>>());
    let p = project(&protocol);
    let q: RoleProgram<1> = project(&protocol);
    let queue = TransportQueue::new();
    let queue = &queue;
    let mut slab = vec![0; 1024 * 1024];
    let mut kit = SessionKitStorage::uninit();
    let rv = kit.init().rendezvous(&mut slab, queue).unwrap();
    let mut vm = rv.enter(SessionId::new(42), &p).unwrap();
    let mut io = rv.enter(SessionId::new(42), &q).unwrap();
    let [mut vm, mut control_vm] = vm.par().unwrap();
    let [mut io, mut control_io] = io.par().unwrap();
    control_vm.send::<g::Msg<233, u32>>(&42).await?;
    assert_eq!(control_io.recv::<g::Msg<233, u32>>().await?, 42);

    let result = hibana_runtime::race(
        async {
            let _ = guest
                .next_file::<protocol::FdClosedRet, 0>(&mut vm, 4)
                .await
                .unwrap();
            Ok::<(), u8>(())
        },
        async {
            io.recv::<protocol::FdCloseReqMsg>().await.unwrap();
            Err::<(), u8>(1)
        },
    )
    .await;
    assert_eq!(result, Err(1));
    assert!(matches!(
        guest.resume_wasi_boundary(protocol::BudgetRun::new(0, 0, 100)),
        Err(ExchangeError::Wasm(WasmError::PendingCall))
    ));
    Ok(())
}
