//! Boundary-sized paths use real file Endpoints; oversized calls remain retryable.
use super::*;
use crate::choreofs::{ChoreoFsObject, ChoreoFsObjectSet, FdSpec, ObjectId};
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
    constant(value, body);
    body.extend_from_slice(&[0x47, 0x04, 0x40, 0, 0x0b]);
}
fn module(body: &[u8]) -> Vec<u8> {
    fn leb(mut value: usize, out: &mut Vec<u8>) {
        loop {
            let byte = (value & 127) as u8;
            value >>= 7;
            out.push(byte | if value == 0 { 0 } else { 128 });
            if value == 0 {
                break;
            }
        }
    }
    fn section(module: &mut Vec<u8>, kind: u8, bytes: &[u8]) {
        module.push(kind);
        leb(bytes.len(), module);
        module.extend_from_slice(bytes);
    }
    let mut module = b"\0asm\x01\0\0\0".to_vec();
    section(
        &mut module,
        1,
        &[
            5, 0x60, 9, 0x7f, 0x7f, 0x7f, 0x7f, 0x7f, 0x7e, 0x7e, 0x7f, 0x7f, 1, 0x7f, 0x60, 5,
            0x7f, 0x7f, 0x7f, 0x7f, 0x7f, 1, 0x7f, 0x60, 1, 0x7f, 1, 0x7f, 0x60, 1, 0x7f, 0, 0x60,
            0, 0,
        ],
    );
    let mut imports = vec![4];
    for (name, ty) in [
        (b"path_open".as_slice(), 0),
        (b"path_filestat_get".as_slice(), 1),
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
    module
}
#[hibana_runtime::main(Clock(0))]
#[test]
async fn maximum_paths_succeed_after_oversized_open_and_stat_refuse_without_writing_outputs()
-> Result<(), ExchangeError> {
    const LIMIT: usize = protocol::WASIP1_PATH_CHUNK_CAPACITY;
    let path = [b'p'; LIMIT];
    let mut body = vec![0];
    for at in 0..=LIMIT {
        constant(256 + at as u32, &mut body);
        constant(u32::from(b'p'), &mut body);
        body.extend_from_slice(&[0x3a, 0, 0]);
    }
    constant(32, &mut body);
    constant(777, &mut body);
    body.extend_from_slice(&[0x36, 2, 0]);
    for at in 64..128 {
        constant(at, &mut body);
        constant(0x51, &mut body);
        body.extend_from_slice(&[0x3a, 0, 0]);
    }
    for (length, errno) in [(LIMIT + 1, 37), (LIMIT, 0)] {
        for value in [3, 0, 256, length as u32, 0] {
            constant(value, &mut body);
        }
        body.extend_from_slice(&[0x42, 2, 0x42, 0]);
        for value in [0, 32] {
            constant(value, &mut body);
        }
        body.extend_from_slice(&[0x10, 0]);
        equal(errno, &mut body);
        constant(32, &mut body);
        body.extend_from_slice(&[0x28, 2, 0]);
        equal(if errno == 0 { 4 } else { 777 }, &mut body);
        for value in [3, 0, 256, length as u32, 64] {
            constant(value, &mut body);
        }
        body.extend_from_slice(&[0x10, 1]);
        equal(errno, &mut body);
        if errno != 0 {
            for at in 64..128 {
                constant(at, &mut body);
                body.extend_from_slice(&[0x2d, 0, 0]);
                equal(0x51, &mut body);
            }
        }
    }
    constant(4, &mut body);
    body.extend_from_slice(&[0x10, 2]);
    equal(0, &mut body);
    constant(0, &mut body);
    body.extend_from_slice(&[0x10, 3, 0x0b]);
    let module = module(&body);
    let source = g::seq(
        g::send::<0, 1, g::Msg<233, ()>>(),
        g::seq(
            g::seq(
                g::send::<2, 1, protocol::PathOpenReqMsg>(),
                g::send::<1, 2, protocol::PathOpenRetMsg>(),
            ),
            g::seq(
                g::seq(
                    g::send::<2, 1, protocol::PathFilestatGetReqMsg>(),
                    g::send::<1, 2, protocol::PathFilestatGetRetMsg>(),
                ),
                g::seq(
                    g::send::<2, 1, protocol::FdCloseReqMsg>(),
                    g::send::<1, 2, protocol::FdCloseRetMsg>(),
                ),
            ),
        ),
    );
    let p = project::<0>(&source);
    let q = project::<1>(&source);
    let f = project::<2>(&source);
    let queue = TransportQueue::new();
    let mut slab = vec![0; 1024 * 1024];
    let mut kit = SessionKitStorage::uninit();
    let rv = kit
        .init()
        .rendezvous(&mut slab, &queue)
        .expect("path test rendezvous");
    let session = SessionId::new(83);
    let mut root = rv.enter(session, &p).expect("path test root");
    let mut owner = rv.enter(session, &q).expect("path test owner");
    let file = rv.enter(session, &f).expect("path test file");
    root.send::<g::Msg<233, ()>>(&()).await?;
    owner.recv::<g::Msg<233, ()>>().await?;
    let object = ChoreoFsObject::readable(
        &path,
        ObjectId(1),
        FdSpec::new(4, 2),
        &[],
        protocol::FdBinding::read(protocol::FdReadRow::Base),
    );
    let objects = ChoreoFsObjectSet::new([object]);
    let fs = objects.choreofs();
    let files = ChoreoFsFiles::new(root).file(ChoreoFsFile::new(object, file))?;
    let mut memory = vec![0; crate::GUEST_MEMORY_PAGE_SIZE];
    let mut storage = Box::new(HibanaWasiGuestStorage::uninit());
    let guest = storage.init(&module, GuestMemory::new(&mut memory), files)?;
    async {
        async {
            let (exit, _files) = guest.run().await?;
            assert_eq!(exit.status(), 0);
        };
        async {
            let request = owner.recv::<protocol::PathOpenReqMsg>().await?;
            assert_eq!(protocol::PathOpenReq::request(&request).0.path(), path);
            let opened = fs.path_open(request).opened_ret();
            assert_eq!(opened.0.errno(), 0);
            owner.send::<protocol::PathOpenRetMsg>(&opened).await?;
            let request = owner.recv::<protocol::PathFilestatGetReqMsg>().await?;
            assert_eq!(
                protocol::PathFilestatGetReq::request(&request).0.path(),
                path
            );
            let stat = fs.path_filestat_get(request);
            assert_eq!(stat.0.errno(), 0);
            owner.send::<protocol::PathFilestatGetRetMsg>(&stat).await?;
            let closed = fs.fd_close(owner.recv::<protocol::FdCloseReqMsg>().await?);
            owner.send::<protocol::FdCloseRetMsg>(&closed).await?;
        };
        Ok(())
    }
    .await
}
