//! Actual Wasm reads project a message, not a host-selected workflow step.
use super::*;
use crate::choreofs::{ChoreoFsObject, ChoreoFsObjectSet, FdSpec, ObjectId};

type Loan<'run> = g::Msg<230, Endpoint<'run, 1>>;
type Notice<'bytes> = g::Msg<231, &'bytes [u8]>;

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

fn require_equal(value: u32, body: &mut Vec<u8>) {
    constant(value, body);
    body.extend_from_slice(&[0x47, 0x04, 0x40, 0, 0x0b]);
}

fn read(length: u8, errno: u8, expected: &[u8], body: &mut Vec<u8>) {
    // Set the single iovec's length, call fd_read(4, &iov, 1, &count),
    // and require the guest itself to observe the exact result and bytes.
    constant(68, body);
    constant(u32::from(length), body);
    body.extend_from_slice(&[0x36, 2, 0]);
    for value in [4, 64, 1, 96] {
        constant(value, body);
    }
    body.extend_from_slice(&[0x10, 4]);
    require_equal(u32::from(errno), body);
    constant(96, body);
    body.extend_from_slice(&[0x28, 2, 0]);
    require_equal(expected.len() as u32, body);
    for (index, byte) in expected.iter().enumerate() {
        constant(80 + index as u32, body);
        body.extend_from_slice(&[0x2d, 0, 0]);
        require_equal(u32::from(*byte), body);
    }
}

#[hibana_runtime::main(Clock(0))]
#[test]
async fn incoming_file_reads_one_message_in_chunks_and_retries_an_unadmitted_read()
-> Result<(), ExchangeError> {
    // The long value exceeds the WASI chunk limit; no application receiver
    // prepares chunks, handles an fd_read message or fabricates a completion.
    for payload in [vec![], b"actual notice".to_vec(), (0..150).collect()] {
        let mut body = vec![0];
        read(0, 0, &[], &mut body);
        read(7, 2, &[], &mut body);
        body.extend_from_slice(&[0x41, 3, 0x10, 2]);
        require_equal(0, &mut body);
        for bytes in payload.chunks(7) {
            read(7, 0, bytes, &mut body);
        }
        // An empty incoming message must also be received exactly once.
        read(7, 0, &[], &mut body);
        read(7, 0, &[], &mut body);
        body.extend_from_slice(&[0x41, 0, 0x10, 3, 0x0b]);
        let module = file_module(b"inbox/notice", &body);
        let source = g::seq(
            g::send::<2, 0, Loan>(),
            g::seq(
                g::seq(
                    g::send::<0, 2, protocol::FdCloseReqMsg>(),
                    g::send::<2, 0, protocol::FdCloseRetMsg>(),
                ),
                g::send::<2, 1, Notice>(),
            ),
        );
        let p = project::<0>(&source);
        let f = project::<1>(&source);
        let o = project::<2>(&source);
        let queue = TransportQueue::new();
        let mut slab = vec![0; 1024 * 1024];
        let mut kit = SessionKitStorage::uninit();
        let rv = kit.init().rendezvous(&mut slab, &queue).unwrap();
        let session = SessionId::new(54);
        let mut root = rv.enter(session, &p).unwrap();
        let mut owner = rv.enter(session, &o).unwrap();
        owner.send::<Loan>(rv.enter(session, &f).unwrap()).await?;
        let file = root.recv::<Loan>().await?;
        let object = ChoreoFsObject::readable(
            b"inbox/notice",
            ObjectId(1),
            FdSpec::new(4, 2),
            &[],
            protocol::FdBinding::read(protocol::FdReadRow::Base),
        );
        let mut incoming = [0; 150];
        let files = ChoreoFsFiles::new(root)
            .file(ChoreoFsFile::new(object, file).read_as::<Notice>(&mut incoming))?;
        let mut memory = vec![0; crate::GUEST_MEMORY_PAGE_SIZE];
        let mut storage = Box::new(HibanaWasiGuestStorage::uninit());
        let guest = storage.init(&module, GuestMemory::new(&mut memory), files)?;
        async {
            async {
                let (exit, _) = guest.run().await?;
                assert_eq!(exit.status(), 0);
            };
            async {
                let request = owner.recv::<protocol::FdCloseReqMsg>().await?;
                assert_eq!(protocol::FdCloseReq::request(&request).fd(), 3);
                owner
                    .send::<protocol::FdCloseRetMsg>(&protocol::FdClosedRet(
                        protocol::FdClosed::new(3),
                    ))
                    .await?;
                owner.send::<Notice>(&payload.as_slice()).await?;
            };
            Ok(())
        }
        .await?;
        assert!(
            queue.is_drained(),
            "refused and cached reads emitted extra frames"
        );
    }
    Ok(())
}

#[hibana_runtime::main(Clock(0))]
#[test]
async fn unavailable_and_interrupted_incoming_reads_preserve_the_next_message()
-> Result<(), ExchangeError> {
    let path = b"inbox/notice";
    let mut body = vec![0];
    for (flags, payload) in [(4, b"first".as_slice()), (0, b"second".as_slice())] {
        body.extend_from_slice(&[0x41, 3, 0x41, 0, 0x41, 32]);
        constant(path.len() as u32, &mut body);
        body.extend_from_slice(&[0x41, 0, 0x42, 2, 0x42, 0]);
        constant(flags, &mut body);
        body.extend_from_slice(&[0x41, 0, 0x10, 0]);
        require_equal(0, &mut body);
        read(7, if flags == 4 { 6 } else { 11 }, &[], &mut body);
        // The peer sends only after this real guest observes EAGAIN or ECANCELED.
        body.extend_from_slice(&[0x41, 3, 0x10, 2]);
        require_equal(0, &mut body);
        read(7, 0, payload, &mut body);
        read(7, 0, &[], &mut body);
        body.extend_from_slice(&[0x41, 4, 0x10, 2]);
        require_equal(0, &mut body);
    }
    body.extend_from_slice(&[0x41, 0, 0x10, 3, 0x0b]);
    let module = file_module(path, &body);
    let open = g::seq(
        g::send::<1, 2, protocol::PathOpenReqMsg>(),
        g::send::<2, 1, protocol::PathOpenRetMsg>(),
    );
    let close = g::seq(
        g::send::<1, 2, protocol::FdCloseReqMsg>(),
        g::send::<2, 1, protocol::FdCloseRetMsg>(),
    );
    let visit = g::seq(
        open,
        g::seq(
            g::par(
                g::send::<2, 1, Notice>(),
                g::seq(
                    g::send::<0, 2, protocol::FdCloseReqMsg>(),
                    g::send::<2, 0, protocol::FdCloseRetMsg>(),
                ),
            ),
            close,
        ),
    );
    let source = g::seq(g::send::<2, 0, Loan>(), g::seq(visit, visit));
    let p = project::<0>(&source);
    let f = project::<1>(&source);
    let o = project::<2>(&source);
    let queue = TransportQueue::new();
    let mut slab = vec![0; 1024 * 1024];
    let mut kit = SessionKitStorage::uninit();
    let rv = kit.init().rendezvous(&mut slab, &queue).unwrap();
    let session = SessionId::new(59);
    let mut root = rv.enter(session, &p).unwrap();
    let mut owner = rv.enter(session, &o).unwrap();
    owner.send::<Loan>(rv.enter(session, &f).unwrap()).await?;
    let file = root.recv::<Loan>().await?;
    let object = ChoreoFsObject::readable(
        path,
        ObjectId(1),
        FdSpec::new(4, 2),
        &[],
        protocol::FdBinding::read(protocol::FdReadRow::Base),
    );
    let objects = ChoreoFsObjectSet::new([object]);
    let fs = objects.choreofs();
    let mut incoming = [0; 32];
    let files = ChoreoFsFiles::new(root)
        .file(ChoreoFsFile::new(object, file).read_as::<Notice>(&mut incoming))?;
    let mut memory = vec![0; crate::GUEST_MEMORY_PAGE_SIZE];
    let mut storage = Box::new(HibanaWasiGuestStorage::uninit());
    let guest = storage.init(&module, GuestMemory::new(&mut memory), files)?;
    async {
        async {
            let mut signals = 0;
            let (exit, _) = guest
                .run_with_read_interrupt(async || {
                    hibana_runtime::yield_now().await;
                    signals += 1;
                })
                .await?;
            assert_eq!(signals, 1);
            assert_eq!(exit.status(), 0);
        };
        async {
            let opened = fs
                .path_open(owner.recv::<protocol::PathOpenReqMsg>().await?)
                .opened_ret();
            assert_eq!(opened.0.errno(), 0);
            owner.send::<protocol::PathOpenRetMsg>(&opened).await?;
            let request = owner.recv::<protocol::FdCloseReqMsg>().await?;
            assert_eq!(protocol::FdCloseReq::request(&request).fd(), 3);
            owner.send::<Notice>(&b"first".as_slice()).await?;
            owner
                .send::<protocol::FdCloseRetMsg>(&protocol::FdClosedRet(protocol::FdClosed::new(3)))
                .await?;
            let closed = fs.fd_close(owner.recv::<protocol::FdCloseReqMsg>().await?);
            owner.send::<protocol::FdCloseRetMsg>(&closed).await?;
            let opened = fs
                .path_open(owner.recv::<protocol::PathOpenReqMsg>().await?)
                .opened_ret();
            assert_eq!(opened.0.errno(), 0);
            owner.send::<protocol::PathOpenRetMsg>(&opened).await?;
            let request = owner.recv::<protocol::FdCloseReqMsg>().await?;
            assert_eq!(protocol::FdCloseReq::request(&request).fd(), 3);
            owner.send::<Notice>(&b"second".as_slice()).await?;
            owner
                .send::<protocol::FdCloseRetMsg>(&protocol::FdClosedRet(protocol::FdClosed::new(3)))
                .await?;
            let closed = fs.fd_close(owner.recv::<protocol::FdCloseReqMsg>().await?);
            owner.send::<protocol::FdCloseRetMsg>(&closed).await?;
        };
        Ok(())
    }
    .await?;
    assert!(queue.is_drained());
    Ok(())
}

#[hibana_runtime::main(Clock(0))]
#[test]
async fn incoming_file_capacity_failure_does_not_publish_a_partial_wasi_reply()
-> Result<(), ExchangeError> {
    let mut body = vec![0];
    read(7, 0, b"message", &mut body);
    body.extend_from_slice(&[0x41, 0, 0x10, 3, 0x0b]);
    let module = file_module(b"inbox/notice", &body);
    let source = g::seq(g::send::<2, 0, Loan>(), g::send::<2, 1, Notice>());
    let p = project::<0>(&source);
    let f = project::<1>(&source);
    let o = project::<2>(&source);
    let queue = TransportQueue::new();
    let mut slab = vec![0; 1024 * 1024];
    let mut kit = SessionKitStorage::uninit();
    let rv = kit.init().rendezvous(&mut slab, &queue).unwrap();
    let session = SessionId::new(55);
    let mut root = rv.enter(session, &p).unwrap();
    let mut owner = rv.enter(session, &o).unwrap();
    owner.send::<Loan>(rv.enter(session, &f).unwrap()).await?;
    let file = root.recv::<Loan>().await?;
    let object = ChoreoFsObject::readable(
        b"inbox/notice",
        ObjectId(1),
        FdSpec::new(4, 2),
        &[],
        protocol::FdBinding::read(protocol::FdReadRow::Base),
    );
    let mut incoming = [0xab; 3];
    let files = ChoreoFsFiles::new(root)
        .file(ChoreoFsFile::new(object, file).read_as::<Notice>(&mut incoming))?;
    let mut memory = vec![0xab; crate::GUEST_MEMORY_PAGE_SIZE];
    let mut storage = Box::new(HibanaWasiGuestStorage::uninit());
    let guest = storage.init(&module, GuestMemory::new(&mut memory), files)?;
    owner.send::<Notice>(&b"message".as_slice()).await?;
    assert!(matches!(
        guest.run().await,
        Err(ExchangeError::IncomingMessageTooLarge {
            capacity: 3,
            received: 7,
        })
    ));
    // The source receive was committed; no fabricated error/retry can replay it.
    assert!(matches!(
        guest.run().await,
        Err(ExchangeError::Wasm(WasmError::PendingCall))
    ));
    drop(storage);
    assert_eq!(incoming, [0xab; 3]);
    assert_eq!(&memory[80..87], b"payload");
    assert_eq!(&memory[96..100], &[0; 4]);
    assert!(queue.is_drained());
    Ok(())
}

#[hibana_runtime::main(Clock(0))]
#[test]
async fn cancelling_an_incoming_file_read_keeps_its_exact_pending_import_and_binding()
-> Result<(), ExchangeError> {
    let mut body = vec![0];
    read(7, 0, b"message", &mut body);
    body.extend_from_slice(&[0x41, 0, 0x10, 3, 0x0b]);
    let module = file_module(b"inbox/notice", &body);
    let source = g::seq(g::send::<2, 0, Loan>(), g::send::<2, 1, Notice>());
    let p = project::<0>(&source);
    let f = project::<1>(&source);
    let o = project::<2>(&source);
    let queue = TransportQueue::new();
    let mut slab = vec![0; 1024 * 1024];
    let mut kit = SessionKitStorage::uninit();
    let rv = kit.init().rendezvous(&mut slab, &queue).unwrap();
    let session = SessionId::new(56);
    let mut root = rv.enter(session, &p).unwrap();
    let mut owner = rv.enter(session, &o).unwrap();
    owner.send::<Loan>(rv.enter(session, &f).unwrap()).await?;
    let file = root.recv::<Loan>().await?;
    let object = ChoreoFsObject::readable(
        b"inbox/notice",
        ObjectId(1),
        FdSpec::new(4, 2),
        &[],
        protocol::FdBinding::read(protocol::FdReadRow::Base),
    );
    let mut incoming = [0; 32];
    let files = ChoreoFsFiles::new(root)
        .file(ChoreoFsFile::new(object, file).read_as::<Notice>(&mut incoming))?;
    let mut memory = vec![0; crate::GUEST_MEMORY_PAGE_SIZE];
    let mut storage = Box::new(HibanaWasiGuestStorage::uninit());
    let guest = storage.init(&module, GuestMemory::new(&mut memory), files)?;
    assert!(matches!(
        hibana_runtime::race(
            async {
                guest.run().await?;
                Ok::<(), ExchangeError>(())
            },
            async {
                hibana_runtime::yield_now().await;
                Err(ExchangeError::GuestFilesConsumed)
            },
        )
        .await,
        Err(ExchangeError::GuestFilesConsumed)
    ));
    assert!(guest.files.is_some());
    owner.send::<Notice>(&b"message".as_slice()).await?;
    assert!(matches!(
        guest.run().await,
        Err(ExchangeError::Wasm(WasmError::PendingCall))
    ));
    drop(storage);
    assert_eq!(incoming, [0; 32]);
    assert!(
        !queue.is_drained(),
        "a cancelled receive consumed the later frame"
    );
    Ok(())
}

#[hibana_runtime::main(Clock(0))]
#[test]
async fn incoming_file_read_conveys_the_actual_branch_to_the_guests_other_view()
-> Result<(), ExchangeError> {
    use hibana::runtime::resolver::{DecisionArm, ResolverRef};
    const DECIDE: u16 = 751;
    for left in [true, false] {
        let payload = if left { b"close" } else { b"write" };
        let mut body = vec![0];
        read(7, 0, payload, &mut body);
        if left {
            body.extend_from_slice(&[0x41, 3, 0x10, 2]);
        } else {
            // Write back exactly the bytes received through the file.
            constant(68, &mut body);
            constant(5, &mut body);
            body.extend_from_slice(&[0x36, 2, 0]);
            for value in [1, 64, 1, 96] {
                constant(value, &mut body);
            }
            body.extend_from_slice(&[0x10, 1]);
        }
        require_equal(0, &mut body);
        body.extend_from_slice(&[0x41, 0, 0x10, 3, 0x0b]);
        let module = file_module(b"inbox/notice", &body);
        let source = g::seq(
            g::send::<2, 0, Loan>(),
            g::route(
                g::seq(
                    g::send::<2, 1, Notice>(),
                    g::seq(
                        g::send::<0, 2, protocol::FdCloseReqMsg>(),
                        g::send::<2, 0, protocol::FdCloseRetMsg>(),
                    ),
                ),
                g::seq(
                    g::send::<2, 1, Notice>(),
                    g::seq(
                        g::send::<0, 2, protocol::FdWriteReqMsg>(),
                        g::send::<2, 0, protocol::FdWriteRetMsg>(),
                    ),
                ),
            )
            .resolve::<DECIDE>(),
        );
        let p = project::<0>(&source);
        let f = project::<1>(&source);
        let o = project::<2>(&source);
        let queue = TransportQueue::new();
        let mut slab = vec![0; 1024 * 1024];
        let mut kit = SessionKitStorage::uninit();
        let rv = kit.init().rendezvous(&mut slab, &queue).unwrap();
        rv.set_resolver(
            &o,
            ResolverRef::<DECIDE>::decision_state(&left, |left| {
                Ok(if *left {
                    DecisionArm::Left
                } else {
                    DecisionArm::Right
                })
            }),
        )
        .unwrap();
        let session = SessionId::new(57);
        let mut root = rv.enter(session, &p).unwrap();
        let mut owner = rv.enter(session, &o).unwrap();
        owner.send::<Loan>(rv.enter(session, &f).unwrap()).await?;
        let file = root.recv::<Loan>().await?;
        let object = ChoreoFsObject::readable(
            b"inbox/notice",
            ObjectId(1),
            FdSpec::new(4, 2),
            &[],
            protocol::FdBinding::read(protocol::FdReadRow::Base),
        );
        let mut incoming = [0; 32];
        let files = ChoreoFsFiles::new(root)
            .file(ChoreoFsFile::new(object, file).read_as::<Notice>(&mut incoming))?;
        let mut memory = vec![0; crate::GUEST_MEMORY_PAGE_SIZE];
        let mut storage = Box::new(HibanaWasiGuestStorage::uninit());
        let guest = storage.init(&module, GuestMemory::new(&mut memory), files)?;
        async {
            async {
                let (exit, _) = guest.run().await?;
                assert_eq!(exit.status(), 0);
            };
            async {
                owner.send::<Notice>(&payload.as_slice()).await?;
                if left {
                    let request = owner.recv::<protocol::FdCloseReqMsg>().await?;
                    assert_eq!(protocol::FdCloseReq::request(&request).fd(), 3);
                    owner
                        .send::<protocol::FdCloseRetMsg>(&protocol::FdClosedRet(
                            protocol::FdClosed::new(3),
                        ))
                        .await?;
                } else {
                    let request = owner.recv::<protocol::FdWriteReqMsg>().await?;
                    assert_eq!(
                        protocol::FdWriteReq::request(&request).0.as_bytes(),
                        payload
                    );
                    owner
                        .send::<protocol::FdWriteRetMsg>(&protocol::FdWriteDoneRet(
                            protocol::FdWriteDone::new(1, 5),
                        ))
                        .await?;
                }
                Ok(())
            };
            Ok(())
        }
        .await?;
        assert!(queue.is_drained());
    }
    Ok(())
}

#[hibana_runtime::main(Clock(0))]
#[test]
async fn reopening_an_incoming_file_receives_a_fresh_message_in_the_same_continuation()
-> Result<(), ExchangeError> {
    let path = b"inbox/notice";
    let mut body = vec![0];
    for payload in [b"first".as_slice(), b"second".as_slice()] {
        body.extend_from_slice(&[0x41, 3, 0x41, 0, 0x41, 32]);
        constant(path.len() as u32, &mut body);
        body.extend_from_slice(&[0x41, 0, 0x42, 2, 0x42, 0, 0x41, 0, 0x41, 0, 0x10, 0]);
        require_equal(0, &mut body);
        read(7, 0, payload, &mut body);
        read(7, 0, &[], &mut body);
        body.extend_from_slice(&[0x41, 4, 0x10, 2]);
        require_equal(0, &mut body);
    }
    body.extend_from_slice(&[0x41, 0, 0x10, 3, 0x0b]);
    let module = file_module(path, &body);
    let cycle = g::seq(
        g::seq(
            g::send::<1, 2, protocol::PathOpenReqMsg>(),
            g::send::<2, 1, protocol::PathOpenRetMsg>(),
        ),
        g::seq(
            g::send::<2, 1, Notice>(),
            g::seq(
                g::send::<1, 2, protocol::FdCloseReqMsg>(),
                g::send::<2, 1, protocol::FdCloseRetMsg>(),
            ),
        ),
    );
    let source = g::seq(g::send::<2, 0, Loan>(), g::seq(cycle, cycle));
    let p = project::<0>(&source);
    let f = project::<1>(&source);
    let o = project::<2>(&source);
    let queue = TransportQueue::new();
    let mut slab = vec![0; 1024 * 1024];
    let mut kit = SessionKitStorage::uninit();
    let rv = kit.init().rendezvous(&mut slab, &queue).unwrap();
    let session = SessionId::new(58);
    let mut root = rv.enter(session, &p).unwrap();
    let mut owner = rv.enter(session, &o).unwrap();
    owner.send::<Loan>(rv.enter(session, &f).unwrap()).await?;
    let file = root.recv::<Loan>().await?;
    let object = ChoreoFsObject::readable(
        path,
        ObjectId(1),
        FdSpec::new(4, 2),
        &[],
        protocol::FdBinding::read(protocol::FdReadRow::Base),
    );
    let objects = ChoreoFsObjectSet::new([object]);
    let fs = objects.choreofs();
    let mut incoming = [0; 32];
    let files = ChoreoFsFiles::new(root)
        .file(ChoreoFsFile::new(object, file).read_as::<Notice>(&mut incoming))?;
    let mut memory = vec![0; crate::GUEST_MEMORY_PAGE_SIZE];
    let mut storage = Box::new(HibanaWasiGuestStorage::uninit());
    let guest = storage.init(&module, GuestMemory::new(&mut memory), files)?;
    async {
        async {
            let (exit, _) = guest.run().await?;
            assert_eq!(exit.status(), 0);
        };
        async {
            for payload in [b"first".as_slice(), b"second".as_slice()] {
                let opened = fs
                    .path_open(owner.recv::<protocol::PathOpenReqMsg>().await?)
                    .opened_ret();
                assert_eq!(opened.0.errno(), 0);
                owner.send::<protocol::PathOpenRetMsg>(&opened).await?;
                owner.send::<Notice>(&payload).await?;
                let closed = fs.fd_close(owner.recv::<protocol::FdCloseReqMsg>().await?);
                owner.send::<protocol::FdCloseRetMsg>(&closed).await?;
            }
        };
        Ok(())
    }
    .await?;
    assert!(queue.is_drained());
    Ok(())
}
