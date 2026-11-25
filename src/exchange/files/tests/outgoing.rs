//! Real Wasm closes send their declared message without an application adapter.
use super::*;
use crate::choreofs::{ChoreoFsObject, ChoreoFsObjectSet, FdSpec, ObjectId};

type Loan<'run> = g::Msg<230, Endpoint<'run, 1>>;
type Submitted<'bytes> = g::Msg<231, &'bytes [u8]>;
type Number = g::Msg<231, u32>;
type Reply<'bytes> = g::Msg<232, &'bytes [u8]>;
type Done = g::Msg<233, ()>;

fn programs<M: g::Message>() -> (
    RoleProgram<0>,
    RoleProgram<1>,
    RoleProgram<2>,
    RoleProgram<3>,
) {
    let metadata = g::route(
        g::seq(
            g::send::<1, 3, protocol::PathOpenReqMsg>(),
            g::send::<3, 1, protocol::PathOpenRetMsg>(),
        ),
        g::route(
            g::seq(
                g::send::<1, 3, protocol::FdWriteObjectReqMsg>(),
                g::send::<3, 1, protocol::FdWriteObjectRetMsg>(),
            ),
            g::seq(
                g::send::<1, 3, protocol::FdCloseReqMsg>(),
                g::send::<3, 1, protocol::FdCloseRetMsg>(),
            ),
        ),
    )
    .roll();
    let source = g::seq(
        g::send::<3, 0, Loan>(),
        g::par(
            g::seq(metadata, g::send::<0, 3, Done>()),
            g::seq(
                g::seq(
                    g::send::<0, 2, protocol::FdCloseReqMsg>(),
                    g::send::<2, 0, protocol::FdCloseRetMsg>(),
                ),
                g::seq(g::send::<1, 2, M>(), g::send::<2, 1, Reply>()),
            ),
        ),
    );
    (
        project(&source),
        project(&source),
        project(&source),
        project(&source),
    )
}
fn object() -> ChoreoFsObject<'static> {
    ChoreoFsObject::read_write(
        b"service/submit",
        ObjectId(1),
        FdSpec::new(4, 66),
        b"",
        protocol::FdBinding {
            read: Some(protocol::FdReadRow::Base),
            write: Some(protocol::FdWriteRow::Object),
            readdir: None,
        },
    )
}
fn constant(mut value: u32, body: &mut Vec<u8>) {
    body.push(0x41);
    loop {
        let byte = (value & 127) as u8;
        value >>= 7;
        let last = value == 0 && byte & 64 == 0;
        body.push(byte | if last { 0 } else { 128 });
        if last {
            break;
        }
    }
}
fn equal(expected: u32, body: &mut Vec<u8>) {
    constant(expected, body);
    body.extend_from_slice(&[0x47, 0x04, 0x40, 0, 0x0b]);
}
fn open(flags: u32, append: u32, body: &mut Vec<u8>) {
    for value in [3, 0, 32, object().path().len() as u32, flags] {
        constant(value, body);
    }
    body.extend_from_slice(&[0x42, 0xc2, 0, 0x42, 0]);
    constant(append, body);
    constant(0, body);
    body.extend_from_slice(&[0x10, 0]);
    equal(0, body);
}
fn write(pointer: u32, length: u32, errno: u32, count: u32, body: &mut Vec<u8>) {
    constant(64, body);
    constant(pointer, body);
    body.extend_from_slice(&[0x36, 2, 0]);
    constant(68, body);
    constant(length, body);
    body.extend_from_slice(&[0x36, 2, 0]);
    for value in [4, 64, 1, 4] {
        constant(value, body);
    }
    body.extend_from_slice(&[0x10, 1]);
    equal(errno, body);
    constant(4, body);
    body.extend_from_slice(&[0x28, 2, 0]);
    equal(count, body);
}
fn close(fd: u32, errno: u32, body: &mut Vec<u8>) {
    constant(fd, body);
    body.extend_from_slice(&[0x10, 2]);
    equal(errno, body);
}
fn reply(body: &mut Vec<u8>) {
    // A read-only reopen and close must not submit the outgoing message again.
    for value in [3, 0, 32, object().path().len() as u32, 0] {
        constant(value, body);
    }
    body.extend_from_slice(&[0x42, 2, 0x42, 0]);
    for value in [0, 0] {
        constant(value, body);
    }
    body.extend_from_slice(&[0x10, 0]);
    equal(0, body);
    constant(64, body);
    constant(80, body);
    body.extend_from_slice(&[0x36, 2, 0]);
    constant(68, body);
    constant(7, body);
    body.extend_from_slice(&[0x36, 2, 0]);
    for value in [4, 64, 1, 4] {
        constant(value, body);
    }
    body.extend_from_slice(&[0x10, 4]);
    equal(0, body);
    constant(4, body);
    body.extend_from_slice(&[0x28, 2, 0]);
    equal(2, body);
    for (offset, byte) in b"ok".iter().enumerate() {
        constant(80 + offset as u32, body);
        body.extend_from_slice(&[0x2d, 0, 0]);
        equal(u32::from(*byte), body);
    }
    close(4, 0, body);
    constant(0, body);
    body.extend_from_slice(&[0x10, 3, 0x0b]);
}

#[hibana_runtime::main(Clock(0))]
#[test]
async fn outgoing_closes_preserve_partial_append_and_capacity_data_and_retry_unavailable_sends()
-> Result<(), ExchangeError> {
    for (capacity, partial, append, nonblocking) in
        [false, true].into_iter().flat_map(|nonblocking| {
            [
                (8, false, false, nonblocking),
                (8, true, false, nonblocking),
                (8, false, true, nonblocking),
                (3, false, false, nonblocking),
            ]
        })
    {
        let mut body = vec![0];
        let flags = if nonblocking { 4 } else { 0 };
        open(8, flags, &mut body);
        if capacity == 3 {
            write(80, 7, 51, 0, &mut body);
            write(80, 3, 0, 3, &mut body);
        } else if partial {
            write(80, 7, 0, 3, &mut body);
            write(83, 4, 0, 3, &mut body);
            write(86, 1, 0, 1, &mut body);
        } else if append {
            write(80, 3, 0, 3, &mut body);
            open(0, flags | 1, &mut body);
            write(83, 4, 0, 4, &mut body);
        } else {
            write(80, 7, 0, 7, &mut body);
        }
        close(4, 2, &mut body); // This ordinary message is not enabled yet.
        close(1, 0, &mut body); // The required independent root call.
        close(4, 0, &mut body);
        reply(&mut body);
        let module = file_module(object().path(), &body);
        let (p, f, o, m) = programs::<Submitted>();
        let queue = TransportQueue::new();
        let mut slab = vec![0; 1024 * 1024];
        let mut kit = SessionKitStorage::uninit();
        let rv = kit.init().rendezvous(&mut slab, &queue).unwrap();
        let session = SessionId::new(61);
        let mut metadata = rv.enter(session, &m).unwrap();
        let mut root = rv.enter(session, &p).unwrap();
        let mut owner = rv.enter(session, &o).unwrap();
        metadata
            .send::<Loan>(rv.enter(session, &f).unwrap())
            .await?;
        let file = root.recv::<Loan>().await?;
        let objects = ChoreoFsObjectSet::new([object()]);
        let fs = objects.choreofs();
        let mut outgoing = vec![0xab; capacity];
        let mut incoming = [0; 8];
        let files = ChoreoFsFiles::new(root).file(
            ChoreoFsFile::new(object(), file)
                .write_as::<Submitted>(&mut outgoing)
                .read_as::<Reply>(&mut incoming),
        )?;
        let mut memory = vec![0; crate::GUEST_MEMORY_PAGE_SIZE];
        let mut storage = Box::new(HibanaWasiGuestStorage::uninit());
        let guest = storage.init(&module, GuestMemory::new(&mut memory), files)?;
        let mut actual_bytes = Vec::new();
        async {
            async {
                let (exit, files) = guest.run().await?;
                assert_eq!(exit.status(), 0);
                let (mut root, _files) = files.into_parts();
                root.send::<Done>(&()).await?;
                Ok::<_, ExchangeError>(_files)
            };
            async {
                loop {
                    let label = metadata.offer().await?.label();
                    match label {
                        protocol::LABEL_WASI_PATH_OPEN => {
                            let received = metadata.recv::<protocol::PathOpenReqMsg>().await?;
                            let clear =
                                protocol::PathOpenReq::request(&received).0.open_flags() & 8 != 0;
                            let opened = fs.path_open(received).opened_ret();
                            if opened.0.errno() == 0 && clear {
                                actual_bytes.clear();
                            }
                            metadata.send::<protocol::PathOpenRetMsg>(&opened).await?;
                        }
                        protocol::LABEL_WASI_FD_WRITE_OBJECT => {
                            let received = metadata.recv::<protocol::FdWriteObjectReqMsg>().await?;
                            let write = fs.fd_write(received);
                            assert!(write.is_writable());
                            let count = if partial {
                                write.bytes().len().min(3)
                            } else {
                                write.bytes().len()
                            };
                            actual_bytes.extend_from_slice(&write.bytes()[..count]);
                            let reply = protocol::FdWriteDoneRet(protocol::FdWriteDone::new(
                                write.request().fd(),
                                count as u8,
                            ));
                            metadata
                                .send::<protocol::FdWriteObjectRetMsg>(&reply)
                                .await?;
                        }
                        protocol::LABEL_WASI_FD_CLOSE => {
                            let r = fs.fd_close(metadata.recv::<protocol::FdCloseReqMsg>().await?);
                            metadata.send::<protocol::FdCloseRetMsg>(&r).await?;
                        }
                        233 => {
                            metadata.recv::<Done>().await?;
                            break;
                        }
                        label => panic!("unexpected metadata {label}"),
                    }
                }
                Ok::<(), ExchangeError>(())
            };
            async {
                let request = owner.recv::<protocol::FdCloseReqMsg>().await?;
                assert_eq!(protocol::FdCloseReq::request(&request).fd(), 1);
                owner
                    .send::<protocol::FdCloseRetMsg>(&protocol::FdClosedRet(
                        protocol::FdClosed::new(1),
                    ))
                    .await?;
                let bytes = owner.recv::<Submitted>().await?.to_vec();
                assert_eq!(
                    bytes,
                    if capacity == 3 {
                        b"pay".as_slice()
                    } else {
                        b"payload".as_slice()
                    }
                );
                owner.send::<Reply>(&b"ok".as_slice()).await?;
                Ok::<(), ExchangeError>(())
            };
        }
        .await?;
        drop(storage);
        assert_eq!(
            actual_bytes,
            if capacity == 3 {
                b"pay".as_slice()
            } else {
                b"payload".as_slice()
            }
        );
        assert!(queue.is_drained(), "refusals emitted extra frames");
    }
    Ok(())
}

#[hibana_runtime::main(Clock(0))]
#[test]
async fn malformed_outgoing_payload_is_refused_before_admission_and_truncation_can_repair_it()
-> Result<(), ExchangeError> {
    let mut body = vec![0];
    open(8, 0, &mut body);
    write(80, 7, 0, 7, &mut body);
    close(4, 28, &mut body);
    open(8, 0, &mut body);
    write(80, 4, 0, 4, &mut body);
    close(1, 0, &mut body);
    close(4, 0, &mut body);
    reply(&mut body);
    let module = file_module(object().path(), &body);
    let (p, f, o, m) = programs::<Number>();
    let queue = TransportQueue::new();
    let mut slab = vec![0; 1024 * 1024];
    let mut kit = SessionKitStorage::uninit();
    let rv = kit.init().rendezvous(&mut slab, &queue).unwrap();
    let session = SessionId::new(62);
    let mut metadata = rv.enter(session, &m).unwrap();
    let mut root = rv.enter(session, &p).unwrap();
    let mut owner = rv.enter(session, &o).unwrap();
    metadata
        .send::<Loan>(rv.enter(session, &f).unwrap())
        .await?;
    let file = root.recv::<Loan>().await?;
    let objects = ChoreoFsObjectSet::new([object()]);
    let fs = objects.choreofs();
    let mut outgoing = [0; 8];
    let mut incoming = [0; 8];
    let files = ChoreoFsFiles::new(root).file(
        ChoreoFsFile::new(object(), file)
            .read_as::<Reply>(&mut incoming)
            .write_as::<Number>(&mut outgoing),
    )?;
    let mut memory = vec![0; crate::GUEST_MEMORY_PAGE_SIZE];
    let mut storage = Box::new(HibanaWasiGuestStorage::uninit());
    let guest = storage.init(&module, GuestMemory::new(&mut memory), files)?;
    async {
        async {
            let (exit, files) = guest.run().await?;
            assert_eq!(exit.status(), 0);
            let (mut root, files) = files.into_parts();
            root.send::<Done>(&()).await?;
            Ok::<_, ExchangeError>(files)
        };
        async {
            loop {
                let label = metadata.offer().await?.label();
                match label {
                    protocol::LABEL_WASI_PATH_OPEN => {
                        let r = fs
                            .path_open(metadata.recv::<protocol::PathOpenReqMsg>().await?)
                            .opened_ret();
                        metadata.send::<protocol::PathOpenRetMsg>(&r).await?;
                    }
                    protocol::LABEL_WASI_FD_WRITE_OBJECT => {
                        let r = fs
                            .fd_write(metadata.recv::<protocol::FdWriteObjectReqMsg>().await?)
                            .written();
                        metadata.send::<protocol::FdWriteObjectRetMsg>(&r).await?;
                    }
                    protocol::LABEL_WASI_FD_CLOSE => {
                        let r = fs.fd_close(metadata.recv::<protocol::FdCloseReqMsg>().await?);
                        metadata.send::<protocol::FdCloseRetMsg>(&r).await?;
                    }
                    233 => {
                        metadata.recv::<Done>().await?;
                        break;
                    }
                    label => panic!("unexpected metadata {label}"),
                }
            }
            Ok::<(), ExchangeError>(())
        };
        async {
            owner.recv::<protocol::FdCloseReqMsg>().await?;
            owner
                .send::<protocol::FdCloseRetMsg>(&protocol::FdClosedRet(protocol::FdClosed::new(1)))
                .await?;
            assert_eq!(owner.recv::<Number>().await?, u32::from_be_bytes(*b"payl"));
            owner.send::<Reply>(&b"ok".as_slice()).await?;
            Ok::<(), ExchangeError>(())
        };
    }
    .await?;
    assert!(queue.is_drained());
    Ok(())
}

#[hibana_runtime::main(Clock(0))]
#[test]
async fn cancelling_after_outgoing_acceptance_keeps_the_original_import_and_cannot_resend()
-> Result<(), ExchangeError> {
    let mut body = vec![0];
    open(8, 0, &mut body);
    write(80, 7, 0, 7, &mut body);
    close(1, 0, &mut body);
    close(4, 0, &mut body);
    reply(&mut body);
    let module = file_module(object().path(), &body);
    let (p, f, o, m) = programs::<Submitted>();
    let queue = TransportQueue::new();
    let mut slab = vec![0; 1024 * 1024];
    let mut kit = SessionKitStorage::uninit();
    let rv = kit.init().rendezvous(&mut slab, &queue).unwrap();
    let session = SessionId::new(63);
    let mut metadata = rv.enter(session, &m).unwrap();
    let mut root = rv.enter(session, &p).unwrap();
    let mut owner = rv.enter(session, &o).unwrap();
    metadata
        .send::<Loan>(rv.enter(session, &f).unwrap())
        .await?;
    let file = root.recv::<Loan>().await?;
    let objects = ChoreoFsObjectSet::new([object()]);
    let fs = objects.choreofs();
    let mut outgoing = [0xab; 8];
    let mut incoming = [0xcd; 8];
    let files = ChoreoFsFiles::new(root).file(
        ChoreoFsFile::new(object(), file)
            .write_as::<Submitted>(&mut outgoing)
            .read_as::<Reply>(&mut incoming),
    )?;
    let mut memory = vec![0; crate::GUEST_MEMORY_PAGE_SIZE];
    let mut storage = Box::new(HibanaWasiGuestStorage::uninit());
    let guest = storage.init(&module, GuestMemory::new(&mut memory), files)?;
    let result = hibana_runtime::race(
        async {
            async {
                guest.run().await?;
                Ok::<(), ExchangeError>(())
            };
            async {
                loop {
                    let label = metadata.offer().await?.label();
                    match label {
                        protocol::LABEL_WASI_PATH_OPEN => {
                            let r = fs
                                .path_open(metadata.recv::<protocol::PathOpenReqMsg>().await?)
                                .opened_ret();
                            metadata.send::<protocol::PathOpenRetMsg>(&r).await?;
                        }
                        protocol::LABEL_WASI_FD_WRITE_OBJECT => {
                            let r = fs
                                .fd_write(metadata.recv::<protocol::FdWriteObjectReqMsg>().await?)
                                .written();
                            metadata.send::<protocol::FdWriteObjectRetMsg>(&r).await?;
                        }
                        label => panic!("unexpected metadata {label}"),
                    }
                }
            };
            Ok::<(), ExchangeError>(())
        },
        async {
            owner.recv::<protocol::FdCloseReqMsg>().await?;
            owner
                .send::<protocol::FdCloseRetMsg>(&protocol::FdClosedRet(protocol::FdClosed::new(1)))
                .await?;
            assert_eq!(owner.recv::<Submitted>().await?, b"payload".as_slice());
            // This real receiver commits the send before cancelling the guest.
            Err::<(), _>(ExchangeError::GuestFilesConsumed)
        },
    )
    .await;
    assert!(matches!(result, Err(ExchangeError::GuestFilesConsumed)));
    assert!(guest.files.is_some());
    owner.send::<Reply>(&b"ok".as_slice()).await?;
    assert!(matches!(
        guest.run().await,
        Err(ExchangeError::Wasm(WasmError::PendingCall))
    ));
    drop(storage);
    assert_eq!(&outgoing[..7], b"payload");
    assert_eq!(incoming, [0xcd; 8]);
    Ok(())
}

#[hibana_runtime::main(Clock(0))]
#[test]
async fn malformed_write_reply_cannot_mutate_outgoing_bytes_or_complete_the_original_import()
-> Result<(), ExchangeError> {
    let mut body = vec![0];
    open(8, 0, &mut body);
    write(80, 7, 0, 7, &mut body);
    close(1, 0, &mut body);
    close(4, 0, &mut body);
    reply(&mut body);
    let module = file_module(object().path(), &body);
    let (p, f, _o, m) = programs::<Submitted>();
    let queue = TransportQueue::new();
    let mut slab = vec![0; 1024 * 1024];
    let mut kit = SessionKitStorage::uninit();
    let rv = kit.init().rendezvous(&mut slab, &queue).unwrap();
    let session = SessionId::new(64);
    let mut metadata = rv.enter(session, &m).unwrap();
    let mut root = rv.enter(session, &p).unwrap();
    metadata
        .send::<Loan>(rv.enter(session, &f).unwrap())
        .await?;
    let file = root.recv::<Loan>().await?;
    let objects = ChoreoFsObjectSet::new([object()]);
    let fs = objects.choreofs();
    let mut outgoing = [0xab; 8];
    let files = ChoreoFsFiles::new(root)
        .file(ChoreoFsFile::new(object(), file).write_as::<Submitted>(&mut outgoing))?;
    let mut memory = vec![0; crate::GUEST_MEMORY_PAGE_SIZE];
    let mut storage = Box::new(HibanaWasiGuestStorage::uninit());
    let guest = storage.init(&module, GuestMemory::new(&mut memory), files)?;
    let result = async {
        async {
            guest.run().await?;
            Ok::<(), ExchangeError>(())
        };
        async {
            let opened = fs
                .path_open(metadata.recv::<protocol::PathOpenReqMsg>().await?)
                .opened_ret();
            metadata.send::<protocol::PathOpenRetMsg>(&opened).await?;
            let received = metadata.recv::<protocol::FdWriteObjectReqMsg>().await?;
            let write = fs.fd_write(received);
            assert_eq!(write.bytes(), b"payload");
            let malformed = protocol::FdWriteDoneRet(protocol::FdWriteDone::new(4, 8));
            metadata
                .send::<protocol::FdWriteObjectRetMsg>(&malformed)
                .await?;
            metadata.recv::<Done>().await?;
            Ok::<(), ExchangeError>(())
        };
    }
    .await;
    assert!(matches!(
        result,
        Err(ExchangeError::Codec(CodecError::Malformed))
    ));
    assert!(matches!(
        guest.run().await,
        Err(ExchangeError::Wasm(WasmError::PendingCall))
    ));
    drop(storage);
    assert_eq!(outgoing, [0xab; 8]);
    assert_eq!(
        &memory[4..8],
        &[0; 4],
        "no forged written count reached Wasm"
    );
    Ok(())
}

#[hibana_runtime::main(Clock(0))]
#[test]
async fn acknowledged_close_retries_malformed_bytes_and_waits_for_each_matching_reply()
-> Result<(), ExchangeError> {
    type Short = g::Msg<235, u16>;
    type Byte = g::Msg<236, u8>;
    type Signed = g::Msg<237, i8>;
    type Accepted = g::Msg<234, ()>;
    let mut body = vec![0];
    for (length, errno) in [(7, 28), (1, 28), (2, 0), (4, 0), (4, 0)] {
        open(8, 0, &mut body);
        write(80, length, 0, length, &mut body);
        close(4, errno, &mut body);
    }
    constant(0, &mut body);
    body.extend_from_slice(&[0x10, 3, 0x0b]);
    let module = file_module(object().path(), &body);
    let io = g::seq(
        g::seq(
            g::send::<1, 2, protocol::PathOpenReqMsg>(),
            g::send::<2, 1, protocol::PathOpenRetMsg>(),
        ),
        g::seq(
            g::send::<1, 2, protocol::FdWriteObjectReqMsg>(),
            g::send::<2, 1, protocol::FdWriteObjectRetMsg>(),
        ),
    );
    let accepted = g::seq(g::send::<1, 2, Number>(), g::send::<2, 1, Accepted>());
    let source = g::seq(
        g::send::<2, 0, Loan>(),
        g::seq(
            g::seq(io, io),
            g::seq(
                g::seq(
                    io,
                    g::seq(g::send::<1, 2, Short>(), g::send::<2, 1, Accepted>()),
                ),
                g::seq(g::seq(io, accepted), g::seq(io, accepted)),
            ),
        ),
    );
    let (p, f, o) = (
        project::<0>(&source),
        project::<1>(&source),
        project::<2>(&source),
    );
    let queue = TransportQueue::new();
    let mut slab = vec![0; 1024 * 1024];
    let mut kit = SessionKitStorage::uninit();
    let rv = kit.init().rendezvous(&mut slab, &queue).unwrap();
    let session = SessionId::new(64);
    let mut owner = rv.enter(session, &o).unwrap();
    let mut root = rv.enter(session, &p).unwrap();
    owner.send::<Loan>(rv.enter(session, &f).unwrap()).await?;
    let file = root.recv::<Loan>().await?;
    let objects = ChoreoFsObjectSet::new([object()]);
    let fs = objects.choreofs();
    let mut bytes = [0; 8];
    let files = ChoreoFsFiles::new(root).file(
        ChoreoFsFile::new(object(), file)
            .write_as::<(Number, (Short, (Byte, Signed)))>(&mut bytes)
            .close_with::<Accepted>(),
    )?;
    let mut memory = vec![0; crate::GUEST_MEMORY_PAGE_SIZE];
    let mut storage = Box::new(HibanaWasiGuestStorage::uninit());
    let guest = storage.init(&module, GuestMemory::new(&mut memory), files)?;
    async {
        async {
            let (exit, _) = guest.run().await?;
            assert_eq!(exit.status(), 0);
        };
        async {
            for length in [7, 1, 2, 4, 4] {
                let opened = fs
                    .path_open(owner.recv::<protocol::PathOpenReqMsg>().await?)
                    .opened_ret();
                owner.send::<protocol::PathOpenRetMsg>(&opened).await?;
                let written = fs
                    .fd_write(owner.recv::<protocol::FdWriteObjectReqMsg>().await?)
                    .written();
                owner
                    .send::<protocol::FdWriteObjectRetMsg>(&written)
                    .await?;
                if length == 2 {
                    assert_eq!(owner.recv::<Short>().await?, u16::from_be_bytes(*b"pa"));
                    owner.send::<Accepted>(&()).await?;
                } else if length == 4 {
                    assert_eq!(owner.recv::<Number>().await?, u32::from_be_bytes(*b"payl"));
                    owner.send::<Accepted>(&()).await?;
                }
            }
        };
        Ok(())
    }
    .await?;
    assert!(queue.is_drained());
    Ok(())
}
