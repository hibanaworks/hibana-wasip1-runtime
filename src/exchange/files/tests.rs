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
async fn each_real_wasm_close_uses_its_bound_endpoint() -> Result<(), ExchangeError> {
    for close_errno in [0, 8] {
        let module = module();
        let mut memory = vec![0; crate::GUEST_MEMORY_PAGE_SIZE];
        let protocol = g::seq(
            g::seq(
                g::send::<0, 1, protocol::FdCloseReqMsg>(),
                g::send::<1, 0, protocol::FdCloseRetMsg>(),
            ),
            g::seq(
                g::send::<2, 1, protocol::FdCloseReqMsg>(),
                g::send::<1, 2, protocol::FdCloseRetMsg>(),
            ),
        );
        let p: RoleProgram<0> = project(&protocol);
        let q: RoleProgram<1> = project(&protocol);
        let f: RoleProgram<2> = project(&protocol);
        let queue = TransportQueue::new();
        let mut slab = vec![0; 1024 * 1024];
        let mut kit = SessionKitStorage::uninit();
        let rv = kit.init().rendezvous(&mut slab, &queue).unwrap();
        let root = rv.enter(SessionId::new(40), &p).unwrap();
        let mut owner = rv.enter(SessionId::new(40), &q).unwrap();
        let file = rv.enter(SessionId::new(40), &f).unwrap();
        let object = crate::choreofs::ChoreoFsObject::new(
            b"service/review",
            crate::choreofs::ObjectId(1),
            crate::choreofs::FdSpec::new(4, 64, 0),
        );
        let files = ChoreoFsFiles::new(root).file(object, file)?;
        let mut storage = Box::new(HibanaWasiGuestStorage::uninit());
        let guest = storage.init(&module, GuestMemory::new(&mut memory), files)?;
        async {
            async {
                let (exit, files) = guest.run().await?;
                assert_eq!(exit.status(), 0);
                let (_, (file, ())) = files.into_parts();
                let _original_endpoint = file.into_endpoint();
                assert!(matches!(
                    guest.run().await,
                    Err(ExchangeError::GuestFilesConsumed)
                ));
            };
            async {
                for expected in [3, 4] {
                    let request = owner.recv::<protocol::FdCloseReqMsg>().await?;
                    assert_eq!(protocol::FdCloseReq::request(&request).fd(), expected);
                    owner
                        .send::<protocol::FdCloseRetMsg>(&protocol::FdClosedRet(
                            protocol::FdClosed::new_with_errno(
                                expected,
                                if expected == 3 { close_errno } else { 0 },
                            ),
                        ))
                        .await?;
                }
            };
            Ok(())
        }
        .await?;
        assert_eq!(
            guest.machine.bindings.binding(3).is_some(),
            close_errno != 0
        );
        assert_eq!(guest.machine.bindings.binding(4), None);
    }
    Ok(())
}

#[hibana_runtime::main(Clock(0))]
#[test]
async fn wrong_fd_reply_cannot_complete_or_replay_the_original_wasm_call()
-> Result<(), ExchangeError> {
    let module = module();
    let mut memory = vec![0; crate::GUEST_MEMORY_PAGE_SIZE];
    let protocol = g::seq(
        g::send::<0, 1, protocol::FdCloseReqMsg>(),
        g::send::<1, 0, protocol::FdCloseRetMsg>(),
    );
    let p: RoleProgram<0> = project(&protocol);
    let q: RoleProgram<1> = project(&protocol);
    let queue = TransportQueue::new();
    let mut slab = vec![0; 1024 * 1024];
    let mut kit = SessionKitStorage::uninit();
    let rv = kit.init().rendezvous(&mut slab, &queue).unwrap();
    let root = rv.enter(SessionId::new(41), &p).unwrap();
    let mut owner = rv.enter(SessionId::new(41), &q).unwrap();
    let mut storage = Box::new(HibanaWasiGuestStorage::uninit());
    let guest = storage.init(
        &module,
        GuestMemory::new(&mut memory),
        ChoreoFsFiles::new(root),
    )?;
    async {
        async {
            assert!(matches!(
                guest.run().await,
                Err(ExchangeError::ReturnFdMismatch {
                    expected_fd: 3,
                    actual_fd: 4,
                    ..
                })
            ));
            assert!(matches!(
                guest.run().await,
                Err(ExchangeError::Wasm(WasmError::PendingCall))
            ));
        };
        async {
            owner.recv::<protocol::FdCloseReqMsg>().await?;
            owner
                .send::<protocol::FdCloseRetMsg>(&protocol::FdClosedRet(protocol::FdClosed::new(4)))
                .await?;
        };
        Ok(())
    }
    .await
}

#[hibana_runtime::main(Clock(0))]
#[test]
async fn cancellation_retains_bindings_and_cannot_reissue_an_accepted_import()
-> Result<(), ExchangeError> {
    let module = module();
    let mut memory = vec![0; crate::GUEST_MEMORY_PAGE_SIZE];
    let protocol = g::seq(
        g::send::<0, 1, protocol::FdCloseReqMsg>(),
        g::send::<1, 0, protocol::FdCloseRetMsg>(),
    );
    let p: RoleProgram<0> = project(&protocol);
    let q: RoleProgram<1> = project(&protocol);
    let queue = TransportQueue::new();
    let mut slab = vec![0; 1024 * 1024];
    let mut kit = SessionKitStorage::uninit();
    let rv = kit.init().rendezvous(&mut slab, &queue).unwrap();
    let root = rv.enter(SessionId::new(42), &p).unwrap();
    let mut owner = rv.enter(SessionId::new(42), &q).unwrap();
    let mut storage = Box::new(HibanaWasiGuestStorage::uninit());
    let guest = storage.init(
        &module,
        GuestMemory::new(&mut memory),
        ChoreoFsFiles::new(root),
    )?;
    let result = hibana_runtime::race(
        async {
            guest.run().await.unwrap();
            Ok::<(), u8>(())
        },
        async {
            owner.recv::<protocol::FdCloseReqMsg>().await.unwrap();
            Err::<(), u8>(1)
        },
    )
    .await;
    assert_eq!(result, Err(1));
    assert!(guest.files.is_some());
    assert!(matches!(
        guest.run().await,
        Err(ExchangeError::Wasm(WasmError::PendingCall))
    ));
    Ok(())
}

fn write_module(path: &[u8]) -> Vec<u8> {
    // A real module: path_open(3,path), fd_write(4,"payload"), fd_close(4),
    // proc_exit(close_errno). The latter distinguishes a real completion from
    // merely receiving or buffering a frame.
    let body = [
        0,
        0x41,
        3,
        0x41,
        0,
        0x41,
        32,
        0x41,
        path.len() as u8,
        0x41,
        0,
        0x42,
        0xc0,
        0,
        0x42,
        0,
        0x41,
        0,
        0x41,
        0,
        0x10,
        0,
        0x1a,
        0x41,
        4,
        0x41,
        0xc0,
        0,
        0x41,
        1,
        0x41,
        4,
        0x10,
        1,
        0x1a,
        0x41,
        4,
        0x10,
        2,
        0x10,
        3,
        0x0b,
    ];
    file_module(path, &body)
}

fn file_module(path: &[u8], body: &[u8]) -> Vec<u8> {
    let mut module = b"\0asm\x01\0\0\0".to_vec();
    fn leb(mut n: usize, out: &mut Vec<u8>) {
        loop {
            let b = (n & 127) as u8;
            n >>= 7;
            out.push(b | if n == 0 { 0 } else { 128 });
            if n == 0 {
                break;
            }
        }
    }
    fn section(module: &mut Vec<u8>, tag: u8, bytes: &[u8]) {
        module.push(tag);
        leb(bytes.len(), module);
        module.extend_from_slice(bytes);
    }
    section(
        &mut module,
        1,
        &[
            5, 0x60, 9, 0x7f, 0x7f, 0x7f, 0x7f, 0x7f, 0x7e, 0x7e, 0x7f, 0x7f, 1, 0x7f, 0x60, 4,
            0x7f, 0x7f, 0x7f, 0x7f, 1, 0x7f, 0x60, 1, 0x7f, 1, 0x7f, 0x60, 1, 0x7f, 0, 0x60, 0, 0,
        ],
    );
    let mut imports = vec![4];
    for (name, ty) in [
        (b"path_open".as_slice(), 0),
        (b"fd_write".as_slice(), 1),
        (b"fd_close".as_slice(), 2),
        (b"proc_exit".as_slice(), 3),
    ] {
        let namespace = b"wasi_snapshot_preview1";
        imports.push(namespace.len() as u8);
        imports.extend_from_slice(namespace);
        imports.push(name.len() as u8);
        imports.extend_from_slice(name);
        imports.extend_from_slice(&[0, ty]);
    }
    section(&mut module, 2, &imports);
    section(&mut module, 3, &[1, 4]);
    section(&mut module, 5, &[1, 0, 1]);
    section(
        &mut module,
        7,
        &[1, 6, b'_', b's', b't', b'a', b'r', b't', 0, 4],
    );
    let mut code = vec![1];
    leb(body.len(), &mut code);
    code.extend_from_slice(body);
    section(&mut module, 10, &code);
    let mut data = vec![1, 0, 0x41, 0, 0x0b];
    let mut bytes = vec![0; 87];
    bytes[32..32 + path.len()].copy_from_slice(path);
    bytes[64..68].copy_from_slice(&80u32.to_le_bytes());
    bytes[68..72].copy_from_slice(&7u32.to_le_bytes());
    bytes[80..87].copy_from_slice(b"payload");
    leb(bytes.len(), &mut data);
    data.extend_from_slice(&bytes);
    section(&mut module, 11, &data);
    module
}

#[hibana_runtime::main(Clock(0))]
#[test]
async fn mounted_open_write_close_reach_choreofs_and_the_real_owner_effect()
-> Result<(), ExchangeError> {
    use crate::choreofs::{ChoreoFsObject, ChoreoFsObjectSet, FdSpec, ObjectId};
    let module = write_module(b"service/review");
    let mut memory = vec![0; crate::GUEST_MEMORY_PAGE_SIZE];
    let protocol = g::seq(
        g::seq(
            g::send::<2, 1, protocol::PathOpenReqMsg>(),
            g::send::<1, 2, protocol::PathOpenRetMsg>(),
        ),
        g::seq(
            g::seq(
                g::send::<2, 1, protocol::FdWriteObjectReqMsg>(),
                g::send::<1, 2, protocol::FdWriteObjectRetMsg>(),
            ),
            g::seq(
                g::send::<2, 1, protocol::FdCloseObjectReqMsg>(),
                g::send::<1, 2, protocol::FdCloseObjectRetMsg>(),
            ),
        ),
    );
    // Root has an unrelated allowed operation. A mistaken default/root dispatch
    // cannot accidentally satisfy any of the three mounted-file messages.
    let protocol = g::par(protocol, g::send::<0, 1, g::Msg<233, u32>>());
    let p: RoleProgram<0> = project(&protocol);
    let q: RoleProgram<1> = project(&protocol);
    let f: RoleProgram<2> = project(&protocol);
    let queue = TransportQueue::new();
    let mut slab = vec![0; 1024 * 1024];
    let mut kit = SessionKitStorage::uninit();
    let rv = kit.init().rendezvous(&mut slab, &queue).unwrap();
    let mut root = rv.enter(SessionId::new(43), &p).unwrap();
    let mut owner = rv.enter(SessionId::new(43), &q).unwrap();
    let file = rv.enter(SessionId::new(43), &f).unwrap();
    root.send::<g::Msg<233, u32>>(&42).await?;
    let [mut io, mut control] = owner.par().unwrap();
    assert_eq!(control.recv::<g::Msg<233, u32>>().await?, 42);
    let object = ChoreoFsObject::writable(
        b"service/review",
        ObjectId(1),
        FdSpec::new(4, 64, 0),
        protocol::FdBinding::write(protocol::FdWriteRow::Object),
    );
    let objects = ChoreoFsObjectSet::new([object]);
    let fs = objects.choreofs();
    let files = ChoreoFsFiles::new(root).file(object, file)?;
    let mut storage = Box::new(HibanaWasiGuestStorage::uninit());
    let guest = storage.init(&module, GuestMemory::new(&mut memory), files)?;
    let mut content = Vec::new();
    let mut actual_effects = Vec::new();
    async {
        async {
            let (exit, _files) = guest.run().await?;
            assert_eq!(exit.status(), 0);
        };
        async {
            let opened = fs
                .path_open(io.recv::<protocol::PathOpenReqMsg>().await?)
                .opened_ret();
            assert_eq!(opened.0.errno(), 0);
            io.send::<protocol::PathOpenRetMsg>(&opened).await?;
            let written = {
                let write = fs.fd_write(io.recv::<protocol::FdWriteObjectReqMsg>().await?);
                assert!(write.is_writable());
                content.extend_from_slice(write.bytes());
                write.written()
            };
            io.send::<protocol::FdWriteObjectRetMsg>(&written).await?;
            let closed = fs.fd_close(io.recv::<protocol::FdCloseObjectReqMsg>().await?);
            assert_eq!(closed.0.errno(), 0);
            actual_effects.push(content.clone());
            io.send::<protocol::FdCloseObjectRetMsg>(&closed).await?;
        };
        Ok(())
    }
    .await?;
    assert_eq!(actual_effects, [b"payload".to_vec()]);
    Ok(())
}

#[hibana_runtime::main(Clock(0))]
#[test]
async fn rejected_object_close_can_retry_but_read_only_close_cannot_repeat_the_effect()
-> Result<(), ExchangeError> {
    use crate::choreofs::{ChoreoFsObject, ChoreoFsObjectSet, FdSpec, ObjectId};
    let path = b"service/review";
    let open = |rights: &[u8], body: &mut Vec<u8>| {
        body.extend_from_slice(&[
            0x41,
            3,
            0x41,
            0,
            0x41,
            32,
            0x41,
            path.len() as u8,
            0x41,
            0,
            0x42,
        ]);
        body.extend_from_slice(rights);
        body.extend_from_slice(&[0x42, 0, 0x41, 0, 0x41, 0, 0x10, 0, 0x1a]);
    };
    let write = [0x41, 4, 0x41, 0xc0, 0, 0x41, 1, 0x41, 4, 0x10, 1, 0x1a];
    let close = [0x41, 4, 0x10, 2];
    // The guest itself requires the first close to return EINVAL, the retry to
    // succeed, and the read-only reopen/close to succeed. A fabricated exit is
    // insufficient: every import must finish before proc_exit is reached.
    let mut body = vec![0];
    open(&[0xc0, 0], &mut body);
    body.extend_from_slice(&write);
    body.extend_from_slice(&close);
    body.extend_from_slice(&[0x41, 28, 0x47, 0x04, 0x40, 0, 0x0b]);
    body.extend_from_slice(&write);
    body.extend_from_slice(&close);
    body.extend_from_slice(&[0x04, 0x40, 0, 0x0b]);
    open(&[2], &mut body);
    body.extend_from_slice(&close);
    body.extend_from_slice(&[0x10, 3, 0x0b]);
    let module = file_module(path, &body);
    let mut memory = vec![0; crate::GUEST_MEMORY_PAGE_SIZE];
    let protocol = g::seq(
        g::seq(
            g::send::<2, 1, protocol::PathOpenReqMsg>(),
            g::send::<1, 2, protocol::PathOpenRetMsg>(),
        ),
        g::seq(
            g::seq(
                g::seq(
                    g::send::<2, 1, protocol::FdWriteObjectReqMsg>(),
                    g::send::<1, 2, protocol::FdWriteObjectRetMsg>(),
                ),
                g::seq(
                    g::send::<2, 1, protocol::FdCloseObjectReqMsg>(),
                    g::send::<1, 2, protocol::FdCloseRejectedRetMsg>(),
                ),
            ),
            g::seq(
                g::seq(
                    g::seq(
                        g::send::<2, 1, protocol::FdWriteObjectReqMsg>(),
                        g::send::<1, 2, protocol::FdWriteObjectRetMsg>(),
                    ),
                    g::seq(
                        g::send::<2, 1, protocol::FdCloseObjectReqMsg>(),
                        g::send::<1, 2, protocol::FdCloseObjectRetMsg>(),
                    ),
                ),
                g::seq(
                    g::seq(
                        g::send::<2, 1, protocol::PathOpenReqMsg>(),
                        g::send::<1, 2, protocol::PathOpenRetMsg>(),
                    ),
                    g::seq(
                        g::send::<2, 1, protocol::FdCloseReqMsg>(),
                        g::send::<1, 2, protocol::FdCloseRetMsg>(),
                    ),
                ),
            ),
        ),
    );
    let protocol = g::par(protocol, g::send::<0, 1, g::Msg<233, u32>>());
    let p: RoleProgram<0> = project(&protocol);
    let q: RoleProgram<1> = project(&protocol);
    let f: RoleProgram<2> = project(&protocol);
    let queue = TransportQueue::new();
    let mut slab = vec![0; 1024 * 1024];
    let mut kit = SessionKitStorage::uninit();
    let rv = kit.init().rendezvous(&mut slab, &queue).unwrap();
    let mut root = rv.enter(SessionId::new(48), &p).unwrap();
    let mut owner = rv.enter(SessionId::new(48), &q).unwrap();
    let file = rv.enter(SessionId::new(48), &f).unwrap();
    root.send::<g::Msg<233, u32>>(&42).await?;
    let [mut io, mut control] = owner.par()?;
    assert_eq!(control.recv::<g::Msg<233, u32>>().await?, 42);
    let object = ChoreoFsObject::read_write(
        path,
        ObjectId(1),
        FdSpec::new(4, 66, 0),
        b"result",
        protocol::FdBinding {
            read: Some(protocol::FdReadRow::Base),
            write: Some(protocol::FdWriteRow::Object),
            readdir: None,
        },
    );
    let objects = ChoreoFsObjectSet::new([object]);
    let fs = objects.choreofs();
    let files = ChoreoFsFiles::new(root).file(object, file)?;
    let mut storage = Box::new(HibanaWasiGuestStorage::uninit());
    let guest = storage.init(&module, GuestMemory::new(&mut memory), files)?;
    let mut actual_effects = Vec::new();
    async {
        async {
            let (exit, _) = guest.run().await?;
            assert_eq!(exit.status(), 0);
        };
        async {
            let open = fs
                .path_open(io.recv::<protocol::PathOpenReqMsg>().await?)
                .opened_ret();
            assert_eq!(open.0.errno(), 0);
            io.send::<protocol::PathOpenRetMsg>(&open).await?;
            let write = fs.fd_write(io.recv::<protocol::FdWriteObjectReqMsg>().await?);
            assert_eq!(write.bytes(), b"payload");
            let written = write.written();
            io.send::<protocol::FdWriteObjectRetMsg>(&written).await?;
            let close = fs.fd_close(io.recv::<protocol::FdCloseObjectReqMsg>().await?);
            assert_eq!(close.0.errno(), 0);
            io.send::<protocol::FdCloseRejectedRetMsg>(&protocol::FdCloseRejectedRet::new(4, 28)?)
                .await?;

            let write = fs.fd_write(io.recv::<protocol::FdWriteObjectReqMsg>().await?);
            actual_effects.push(write.bytes().to_vec());
            let written = write.written();
            io.send::<protocol::FdWriteObjectRetMsg>(&written).await?;
            let close = fs.fd_close(io.recv::<protocol::FdCloseObjectReqMsg>().await?);
            io.send::<protocol::FdCloseObjectRetMsg>(&close).await?;

            let open = fs
                .path_open(io.recv::<protocol::PathOpenReqMsg>().await?)
                .opened_ret();
            assert_eq!(open.0.errno(), 0);
            io.send::<protocol::PathOpenRetMsg>(&open).await?;
            let close = fs.fd_close(io.recv::<protocol::FdCloseReqMsg>().await?);
            io.send::<protocol::FdCloseRetMsg>(&close).await?;
        };
        Ok(())
    }
    .await?;
    assert_eq!(actual_effects, [b"payload".to_vec()]);
    assert_eq!(guest.machine.bindings.binding(4), None);
    Ok(())
}

#[hibana_runtime::main(Clock(0))]
#[test]
async fn a_directory_reply_cannot_alias_a_mounted_file_descriptor() -> Result<(), ExchangeError> {
    use crate::choreofs::{ChoreoFsObject, FdSpec, ObjectId};
    let module = write_module(b"private/log");
    let mut memory = vec![0; crate::GUEST_MEMORY_PAGE_SIZE];
    let protocol = g::par(
        g::seq(
            g::send::<0, 1, protocol::PathOpenReqMsg>(),
            g::send::<1, 0, protocol::PathOpenRetMsg>(),
        ),
        g::send::<2, 1, g::Msg<233, u32>>(),
    );
    let p: RoleProgram<0> = project(&protocol);
    let q: RoleProgram<1> = project(&protocol);
    let f: RoleProgram<2> = project(&protocol);
    let queue = TransportQueue::new();
    let mut slab = vec![0; 1024 * 1024];
    let mut kit = SessionKitStorage::uninit();
    let rv = kit.init().rendezvous(&mut slab, &queue).unwrap();
    let root = rv.enter(SessionId::new(44), &p).unwrap();
    let mut owner = rv.enter(SessionId::new(44), &q).unwrap();
    let mut file = rv.enter(SessionId::new(44), &f).unwrap();
    file.send::<g::Msg<233, u32>>(&42).await?;
    let [mut io, mut control] = owner.par().unwrap();
    assert_eq!(control.recv::<g::Msg<233, u32>>().await?, 42);
    let files = ChoreoFsFiles::new(root).file(
        ChoreoFsObject::new(b"service/review", ObjectId(1), FdSpec::new(4, 64, 0)),
        file,
    )?;
    let mut storage = Box::new(HibanaWasiGuestStorage::uninit());
    let guest = storage.init(&module, GuestMemory::new(&mut memory), files)?;
    async {
        async {
            assert!(matches!(
                guest.run().await,
                Err(ExchangeError::ReservedFileDescriptor(4))
            ));
            assert!(matches!(
                guest.run().await,
                Err(ExchangeError::Wasm(WasmError::PendingCall))
            ));
        };
        async {
            io.recv::<protocol::PathOpenReqMsg>().await?;
            io.send::<protocol::PathOpenRetMsg>(&protocol::PathOpenedRet(
                protocol::PathOpened::new_with_binding(
                    4,
                    0,
                    protocol::FdBinding::write(protocol::FdWriteRow::Object),
                ),
            ))
            .await?;
        };
        Ok(())
    }
    .await
}

#[test]
fn failed_bound_guest_initialization_cannot_reinitialize_or_drop_unwritten_endpoints() {
    let protocol = g::seq(
        g::send::<0, 1, protocol::FdCloseReqMsg>(),
        g::send::<1, 0, protocol::FdCloseRetMsg>(),
    );
    let app: RoleProgram<0> = project(&protocol);
    let queue = TransportQueue::new();
    let mut slab = vec![0; 1024 * 1024];
    let mut kit = SessionKitStorage::uninit();
    let rv = kit.init().rendezvous(&mut slab, &queue).unwrap();
    let first = rv.enter(SessionId::new(45), &app).unwrap();
    let second = rv.enter(SessionId::new(46), &app).unwrap();
    let mut first_memory = vec![0; crate::GUEST_MEMORY_PAGE_SIZE];
    let mut second_memory = vec![0; crate::GUEST_MEMORY_PAGE_SIZE];
    let mut storage = Box::new(HibanaWasiGuestStorage::uninit());
    assert!(matches!(
        storage.init(
            &[],
            GuestMemory::new(&mut first_memory),
            ChoreoFsFiles::new(first)
        ),
        Err(ExchangeError::Wasm(_))
    ));
    assert!(matches!(
        storage.init(
            &[],
            GuestMemory::new(&mut second_memory),
            ChoreoFsFiles::new(second)
        ),
        Err(ExchangeError::GuestStorageConsumed)
    ));
    drop(storage);
}

#[hibana_runtime::main(Clock(0))]
#[test]
async fn completed_object_close_returns_access_error_without_replaying_or_faulting_the_guest()
-> Result<(), ExchangeError> {
    use crate::choreofs::{ChoreoFsObject, ChoreoFsObjectSet, FdSpec, ObjectId};
    let path = b"service/review";
    let open_call = [
        0x41,
        3,
        0x41,
        0,
        0x41,
        32,
        0x41,
        path.len() as u8,
        0x41,
        0,
        0x42,
        0xc0,
        0,
        0x42,
        0,
        0x41,
        0,
        0x41,
        0,
        0x10,
        0,
        0x1a,
    ];
    let mut body = vec![0];
    body.extend_from_slice(&open_call);
    body.extend_from_slice(&[0x41, 4, 0x10, 2, 0x04, 0x40, 0, 0x0b]);
    body.extend_from_slice(&open_call);
    body.extend_from_slice(&[0x41, 4, 0x10, 2, 0x41, 2, 0x47, 0x04, 0x40, 0, 0x0b]);
    body.extend_from_slice(&[0x41, 3, 0x10, 2, 0x10, 3, 0x0b]);
    let module = file_module(path, &body);
    let mut memory = vec![0; crate::GUEST_MEMORY_PAGE_SIZE];
    let open = || {
        g::seq(
            g::send::<2, 1, protocol::PathOpenReqMsg>(),
            g::send::<1, 2, protocol::PathOpenRetMsg>(),
        )
    };
    let protocol = g::seq(
        open(),
        g::seq(
            g::seq(
                g::send::<2, 1, protocol::FdCloseObjectReqMsg>(),
                g::send::<1, 2, protocol::FdCloseObjectRetMsg>(),
            ),
            g::seq(
                open(),
                g::seq(
                    g::send::<0, 1, protocol::FdCloseReqMsg>(),
                    g::send::<1, 0, protocol::FdCloseRetMsg>(),
                ),
            ),
        ),
    );
    let p: RoleProgram<0> = project(&protocol);
    let q: RoleProgram<1> = project(&protocol);
    let f: RoleProgram<2> = project(&protocol);
    let queue = TransportQueue::new();
    let mut slab = vec![0; 1024 * 1024];
    let mut kit = SessionKitStorage::uninit();
    let rv = kit.init().rendezvous(&mut slab, &queue).unwrap();
    let root = rv.enter(SessionId::new(49), &p).unwrap();
    let mut owner = rv.enter(SessionId::new(49), &q).unwrap();
    let file = rv.enter(SessionId::new(49), &f).unwrap();
    let object = ChoreoFsObject::writable(
        path,
        ObjectId(1),
        FdSpec::new(4, 64, 0),
        protocol::FdBinding::write(protocol::FdWriteRow::Object),
    );
    let objects = ChoreoFsObjectSet::new([object]);
    let fs = objects.choreofs();
    let files = ChoreoFsFiles::new(root).file(object, file)?;
    let mut storage = Box::new(HibanaWasiGuestStorage::uninit());
    let guest = storage.init(&module, GuestMemory::new(&mut memory), files)?;
    let mut effects = 0;
    async {
        async {
            let (exit, _) = guest.run().await?;
            assert_eq!(exit.status(), 0);
        };
        async {
            let opened = fs
                .path_open(owner.recv::<protocol::PathOpenReqMsg>().await?)
                .opened_ret();
            owner.send::<protocol::PathOpenRetMsg>(&opened).await?;
            let closed = fs.fd_close(owner.recv::<protocol::FdCloseObjectReqMsg>().await?);
            effects += 1;
            owner.send::<protocol::FdCloseObjectRetMsg>(&closed).await?;
            let opened = fs
                .path_open(owner.recv::<protocol::PathOpenReqMsg>().await?)
                .opened_ret();
            owner.send::<protocol::PathOpenRetMsg>(&opened).await?;
            let close = owner.recv::<protocol::FdCloseReqMsg>().await?;
            assert_eq!(protocol::FdCloseReq::request(&close).fd(), 3);
            owner
                .send::<protocol::FdCloseRetMsg>(&protocol::FdClosedRet(protocol::FdClosed::new(3)))
                .await?;
        };
        Ok(())
    }
    .await?;
    assert_eq!(effects, 1);
    assert!(queue.is_drained());
    Ok(())
}

#[hibana_runtime::main(Clock(0))]
#[test]
async fn a_mounted_file_without_the_global_close_cannot_emit_an_effect_request()
-> Result<(), ExchangeError> {
    use crate::choreofs::{ChoreoFsObject, FdSpec, ObjectId};
    let module = module();
    let mut memory = vec![0; crate::GUEST_MEMORY_PAGE_SIZE];
    let protocol = g::seq(
        g::send::<2, 1, g::Msg<233, u32>>(),
        g::seq(
            g::send::<0, 1, protocol::FdCloseReqMsg>(),
            g::send::<1, 0, protocol::FdCloseRetMsg>(),
        ),
    );
    let root_program: RoleProgram<0> = project(&protocol);
    let file_program: RoleProgram<2> = project(&protocol);
    let owner_program: RoleProgram<1> = project(&protocol);
    let queue = TransportQueue::new();
    let mut slab = vec![0; 1024 * 1024];
    let mut kit = SessionKitStorage::uninit();
    let rv = kit.init().rendezvous(&mut slab, &queue).unwrap();
    let root = rv.enter(SessionId::new(47), &root_program).unwrap();
    let mut file = rv.enter(SessionId::new(47), &file_program).unwrap();
    let mut owner = rv.enter(SessionId::new(47), &owner_program).unwrap();
    file.send::<g::Msg<233, u32>>(&42).await?;
    assert_eq!(owner.recv::<g::Msg<233, u32>>().await?, 42);
    let files = ChoreoFsFiles::new(root).file(
        ChoreoFsObject::new(b"service/review", ObjectId(1), FdSpec::new(4, 64, 0)),
        file,
    )?;
    let mut storage = Box::new(HibanaWasiGuestStorage::uninit());
    let guest = storage.init(&module, GuestMemory::new(&mut memory), files)?;
    async {
        async {
            assert!(matches!(guest.run().await, Err(ExchangeError::Endpoint(_))));
        };
        async {
            let request = owner.recv::<protocol::FdCloseReqMsg>().await?;
            assert_eq!(protocol::FdCloseReq::request(&request).fd(), 3);
            owner
                .send::<protocol::FdCloseRetMsg>(&protocol::FdClosedRet(protocol::FdClosed::new(3)))
                .await?;
        };
        Ok(())
    }
    .await?;
    assert!(
        queue.is_drained(),
        "unadmitted file operation emitted a frame"
    );
    Ok(())
}

#[hibana_runtime::main(Clock(0))]
#[test]
async fn a_wasi_request_cannot_wait_for_a_different_view_held_by_the_same_guest()
-> Result<(), ExchangeError> {
    use crate::choreofs::{ChoreoFsObject, FdSpec, ObjectId};
    type Loan<'run> = g::Msg<230, Endpoint<'run, 1>>;
    // The first operation is deliberately early. Its denial must let this
    // same guest execute its required root operation and then retry the file.
    let body = [
        0, 0x41, 4, 0x10, 2, 0x41, 2, 0x47, 0x04, 0x40, 0, 0x0b, 0x41, 3, 0x10, 2, 0x04, 0x40, 0,
        0x0b, 0x41, 4, 0x10, 2, 0x04, 0x40, 0, 0x0b, 0x41, 0, 0x10, 3, 0x0b,
    ];
    let module = file_module(b"service/review", &body);
    let source = g::seq(
        g::send::<2, 0, Loan>(),
        g::seq(
            g::seq(
                g::send::<0, 2, protocol::FdCloseReqMsg>(),
                g::send::<2, 0, protocol::FdCloseRetMsg>(),
            ),
            g::seq(
                g::send::<1, 2, protocol::FdCloseObjectReqMsg>(),
                g::send::<2, 1, protocol::FdCloseObjectRetMsg>(),
            ),
        ),
    );
    let root_program = project::<0>(&source);
    let file_program = project::<1>(&source);
    let owner_program = project::<2>(&source);
    let queue = TransportQueue::new();
    let mut slab = vec![0; 1024 * 1024];
    let mut kit = SessionKitStorage::uninit();
    let rv = kit.init().rendezvous(&mut slab, &queue).unwrap();
    let session = SessionId::new(50);
    let mut owner = rv.enter(session, &owner_program).unwrap();
    let file = rv.enter(session, &file_program).unwrap();
    let mut root = rv.enter(session, &root_program).unwrap();
    owner.send::<Loan>(file).await?;
    let file = root.recv::<Loan>().await?;
    let object = ChoreoFsObject::writable(
        b"service/review",
        ObjectId(1),
        FdSpec::new(4, 64, 0),
        protocol::FdBinding::write(protocol::FdWriteRow::Object),
    );
    let files = ChoreoFsFiles::new(root).file(object, file)?;
    let mut memory = vec![0; crate::GUEST_MEMORY_PAGE_SIZE];
    let mut storage = Box::new(HibanaWasiGuestStorage::uninit());
    let guest = storage.init(&module, GuestMemory::new(&mut memory), files)?;
    let mut effects = 0;
    async {
        async {
            let (exit, _) = guest.run().await?;
            assert_eq!(exit.status(), 0);
        };
        async {
            let request = owner.recv::<protocol::FdCloseReqMsg>().await?;
            assert_eq!(protocol::FdCloseReq::request(&request).fd(), 3);
            owner
                .send::<protocol::FdCloseRetMsg>(&protocol::FdClosedRet(protocol::FdClosed::new(3)))
                .await?;
            let request = owner.recv::<protocol::FdCloseObjectReqMsg>().await?;
            assert_eq!(protocol::FdCloseObjectReq::request(&request).fd(), 4);
            effects += 1;
            owner
                .send::<protocol::FdCloseObjectRetMsg>(&protocol::FdClosedRet(
                    protocol::FdClosed::new(4),
                ))
                .await?;
        };
        Ok(())
    }
    .await?;
    assert_eq!(effects, 1);
    assert!(queue.is_drained());
    Ok(())
}
