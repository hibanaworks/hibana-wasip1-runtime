//! Several file projections share one real Endpoint and its continuation.
use super::*;
use crate::choreofs::{ChoreoFsObject, ChoreoFsObjectSet, FdSpec, ObjectId};

type Loan<'run> = g::Msg<230, Endpoint<'run, 1>>;
type First<'a> = g::Msg<231, &'a [u8]>;
type Second<'a> = g::Msg<232, &'a [u8]>;
type Forbidden<'a> = g::Msg<234, &'a [u8]>;
type FirstReply<'a> = g::Msg<235, &'a [u8]>;
type SecondReply<'a> = g::Msg<236, &'a [u8]>;
type Done = g::Msg<237, ()>;
type Unlock = g::Msg<238, ()>;

fn objects() -> [ChoreoFsObject<'static>; 3] {
    let paths = [
        b"service/first".as_slice(),
        b"service/second",
        b"service/forbidden",
    ];
    core::array::from_fn(|i| {
        ChoreoFsObject::read_write(
            paths[i],
            ObjectId(i as u32),
            FdSpec::new(4 + i as u8, 66, 0),
            b"",
            protocol::FdBinding {
                read: Some(protocol::FdReadRow::Base),
                write: Some(protocol::FdWriteRow::Object),
                readdir: None,
            },
        )
    })
}

#[test]
fn grouped_files_reject_path_and_fd_collisions_before_any_operation() {
    for case in 0..5 {
        let source = g::seq(g::send::<0, 1, Done>(), g::send::<2, 1, Done>());
        let p: RoleProgram<0> = project(&source);
        let f: RoleProgram<1> = project(&source);
        let other: RoleProgram<2> = project(&source);
        let queue = TransportQueue::new();
        let mut slab = vec![0; 1024 * 1024];
        let mut kit = SessionKitStorage::uninit();
        let rv = kit.init().rendezvous(&mut slab, &queue).unwrap();
        let session = SessionId::new(65);
        let root = rv.enter(session, &p).unwrap();
        let file = rv.enter(session, &f).unwrap();
        let [first, second, _] = objects();
        match case {
            0 | 1 => {
                let conflict = ChoreoFsObject::new(
                    if case == 0 {
                        second.path()
                    } else {
                        first.path()
                    },
                    ObjectId(9),
                    FdSpec::new(if case == 0 { 4 } else { 5 }, 66, 0),
                );
                assert!(matches!(
                    ChoreoFsFile::new(first, file).file(conflict),
                    Err(ExchangeError::DuplicateFileBinding { .. })
                ));
            }
            2 => {
                let invalid = ChoreoFsObject::new(b"../escape", ObjectId(9), FdSpec::new(7, 66, 0));
                let group = ChoreoFsFile::new(invalid, file).file(second).unwrap();
                assert!(matches!(
                    ChoreoFsFiles::new(root).file(group),
                    Err(ExchangeError::InvalidFilePath)
                ));
            }
            3 | 4 => {
                let other = rv.enter(session, &other).unwrap();
                let group = ChoreoFsFile::new(first, file).file(second).unwrap();
                let conflict = ChoreoFsFile::new(second, other);
                let rejected = if case == 3 {
                    ChoreoFsFiles::new(root)
                        .file(group)
                        .unwrap()
                        .file(conflict)
                        .is_err()
                } else {
                    ChoreoFsFiles::new(root)
                        .file(conflict)
                        .unwrap()
                        .file(group)
                        .is_err()
                };
                assert!(rejected);
            }
            _ => unreachable!(),
        }
        assert!(
            queue.is_drained(),
            "invalid declarations emitted protocol frames"
        );
    }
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
fn equal(value: u32, body: &mut Vec<u8>) {
    body.extend_from_slice(&[0x21, 0]);
    constant(512, body);
    body.extend_from_slice(&[0x20, 0, 0x36, 2, 0]);
    constant(516, body);
    constant(value, body);
    body.extend_from_slice(&[0x36, 2, 0, 0x20, 0]);
    constant(value, body);
    body.extend_from_slice(&[0x47, 0x04, 0x40, 0, 0x0b]);
}
fn open(index: usize, rights: u8, body: &mut Vec<u8>) {
    // The guest chooses an actual path; the host does not choose a next file.
    let path = objects()[index].path();
    for (offset, byte) in path.iter().enumerate() {
        constant(128 + offset as u32, body);
        constant(u32::from(*byte), body);
        body.extend_from_slice(&[0x3a, 0, 0]);
    }
    for value in [3, 0, 128, path.len() as u32, 0] {
        constant(value, body);
    }
    body.extend_from_slice(&[0x42, rights | if rights & 64 != 0 { 128 } else { 0 }]);
    if rights & 64 != 0 {
        body.push(0);
    }
    body.extend_from_slice(&[0x42, 0, 0x41, 0, 0x41, 0, 0x10, 0]);
    equal(0, body);
}
fn write(fd: u32, pointer: u32, length: u32, body: &mut Vec<u8>) {
    for (address, value) in [(64, pointer), (68, length)] {
        constant(address, body);
        constant(value, body);
        body.extend_from_slice(&[0x36, 2, 0]);
    }
    for value in [fd, 64, 1, 4] {
        constant(value, body);
    }
    body.extend_from_slice(&[0x10, 1]);
    equal(0, body);
    constant(4, body);
    body.extend_from_slice(&[0x28, 2, 0]);
    equal(length, body);
}
fn close(fd: u32, errno: u32, body: &mut Vec<u8>) {
    constant(520, body);
    constant(fd, body);
    body.extend_from_slice(&[0x36, 2, 0]);
    constant(fd, body);
    body.extend_from_slice(&[0x10, 2]);
    equal(errno, body);
}
fn read(fd: u32, expected: &[u8], body: &mut Vec<u8>) {
    for (address, value) in [(64, 256), (68, expected.len() as u32)] {
        constant(address, body);
        constant(value, body);
        body.extend_from_slice(&[0x36, 2, 0]);
    }
    for value in [fd, 64, 1, 4] {
        constant(value, body);
    }
    body.extend_from_slice(&[0x10, 4]);
    equal(0, body);
    constant(4, body);
    body.extend_from_slice(&[0x28, 2, 0]);
    equal(expected.len() as u32, body);
    for (index, byte) in expected.iter().enumerate() {
        constant(256 + index as u32, body);
        body.extend_from_slice(&[0x2d, 0, 0]);
        equal(u32::from(*byte), body);
    }
}

#[hibana_runtime::main(Clock(0))]
#[test]
async fn real_wasm_chooses_file_order_and_retries_on_one_affine_continuation()
-> Result<(), ExchangeError> {
    for second_first in [false, true] {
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
        let first = g::seq(g::send::<1, 2, First>(), g::send::<2, 1, FirstReply>());
        let second = g::seq(g::send::<1, 2, Second>(), g::send::<2, 1, SecondReply>());
        let source = g::seq(
            g::send::<3, 0, Loan>(),
            g::par(
                g::seq(metadata, g::send::<0, 3, Done>()),
                g::seq(
                    g::route(g::seq(first, second), g::seq(second, first)),
                    g::seq(g::send::<0, 2, Unlock>(), g::send::<1, 2, Forbidden>()),
                ),
            ),
        );
        let p: RoleProgram<0> = project(&source);
        let f: RoleProgram<1> = project(&source);
        let o: RoleProgram<2> = project(&source);
        let m: RoleProgram<3> = project(&source);
        let queue = TransportQueue::new();
        let mut slab = vec![0; 1024 * 1024];
        let mut kit = SessionKitStorage::uninit();
        let rv = kit.init().rendezvous(&mut slab, &queue).unwrap();
        let session = SessionId::new(64);
        let mut root = rv.enter(session, &p).unwrap();
        let mut owner = rv.enter(session, &o).unwrap();
        let mut metadata = rv.enter(session, &m).unwrap();
        metadata
            .send::<Loan>(rv.enter(session, &f).unwrap())
            .await?;
        let file = root.recv::<Loan>().await?;
        let [a, b, forbidden] = objects();
        let (mut a_out, mut b_out, mut forbidden_out) = ([0; 8], [0; 8], [0; 8]);
        let (mut a_in, mut b_in) = ([0; 8], [0; 8]);
        let files = ChoreoFsFiles::new(root).file(
            ChoreoFsFile::new(a, file)
                .write_as::<First>(&mut a_out)
                .read_as::<FirstReply>(&mut a_in)
                .file(b)?
                .write_as::<Second>(&mut b_out)
                .read_as::<SecondReply>(&mut b_in)
                .file(forbidden)?
                .write_as::<Forbidden>(&mut forbidden_out),
        )?;
        let mut body = vec![1, 1, 0x7f];
        for index in 0..3 {
            open(index, 66, &mut body);
            write(4 + index as u32, 80, 7, &mut body);
        }
        close(6, 2, &mut body);
        for index in if second_first { [1, 0] } else { [0, 1] } {
            close(4 + index as u32, 0, &mut body);
            // A consumed operation is refused before a second message is sent.
            open(index, 66, &mut body);
            close(4 + index as u32, 2, &mut body);
            open(index, 2, &mut body);
            read(
                4 + index as u32,
                if index == 0 { b"one" } else { b"two" },
                &mut body,
            );
            close(4 + index as u32, 0, &mut body);
        }
        body.extend_from_slice(&[0x41, 0, 0x10, 3, 0x0b]);
        let module = file_module(a.path(), &body);
        let mut memory = vec![0; crate::GUEST_MEMORY_PAGE_SIZE];
        let mut storage = Box::new(HibanaWasiGuestStorage::uninit());
        let guest = storage.init(&module, GuestMemory::new(&mut memory), files)?;
        let fs_objects = ChoreoFsObjectSet::new(objects());
        let fs = fs_objects.choreofs();
        let result = async {
            async {
                let (exit, files) = guest.run().await?;
                assert_eq!(exit.status(), 0);
                let (mut root, (file, ())) = files.into_parts();
                // Recover exactly the one original view, not one per path.
                let original = file.into_endpoint();
                root.send::<Done>(&()).await?;
                Ok::<_, ExchangeError>((root, original))
            };
            async {
                loop {
                    let label = metadata.offer().await?.label();
                    match label {
                        protocol::LABEL_WASI_PATH_OPEN => {
                            let reply = fs
                                .path_open(metadata.recv::<protocol::PathOpenReqMsg>().await?)
                                .opened_ret();
                            metadata.send::<protocol::PathOpenRetMsg>(&reply).await?;
                        }
                        protocol::LABEL_WASI_FD_WRITE_OBJECT => {
                            let request = fs
                                .fd_write(metadata.recv::<protocol::FdWriteObjectReqMsg>().await?);
                            assert!(request.is_writable());
                            let reply = protocol::FdWriteDoneRet(protocol::FdWriteDone::new(
                                request.request().fd(),
                                request.bytes().len() as u8,
                            ));
                            metadata
                                .send::<protocol::FdWriteObjectRetMsg>(&reply)
                                .await?;
                        }
                        protocol::LABEL_WASI_FD_CLOSE => {
                            let reply =
                                fs.fd_close(metadata.recv::<protocol::FdCloseReqMsg>().await?);
                            metadata.send::<protocol::FdCloseRetMsg>(&reply).await?;
                        }
                        237 => {
                            metadata.recv::<Done>().await?;
                            break;
                        }
                        label => panic!("unexpected metadata {label}"),
                    }
                }
                Ok::<(), ExchangeError>(())
            };
            async {
                let branch = owner.offer().await?;
                if second_first {
                    assert_eq!(branch.recv::<Second>().await?, b"payload");
                    owner.send::<SecondReply>(&b"two".as_slice()).await?;
                    assert_eq!(owner.recv::<First>().await?, b"payload");
                    owner.send::<FirstReply>(&b"one".as_slice()).await?;
                } else {
                    assert_eq!(branch.recv::<First>().await?, b"payload");
                    owner.send::<FirstReply>(&b"one".as_slice()).await?;
                    assert_eq!(owner.recv::<Second>().await?, b"payload");
                    owner.send::<SecondReply>(&b"two".as_slice()).await?;
                }
                Ok::<(), ExchangeError>(())
            };
        }
        .await;
        drop(storage);
        if result.is_err() {
            std::eprintln!(
                "guest assertion: actual={}, expected={}, last_close_fd={}",
                u32::from_le_bytes(memory[512..516].try_into().unwrap()),
                u32::from_le_bytes(memory[516..520].try_into().unwrap()),
                u32::from_le_bytes(memory[520..524].try_into().unwrap()),
            );
        }
        result?;
        assert!(queue.is_drained());
    }
    Ok(())
}
