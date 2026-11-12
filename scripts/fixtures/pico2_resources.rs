//! Linked no_std guest + real Endpoint poll exchange. No board startup metadata.
#![cfg_attr(target_os = "none", no_std)]
#![cfg_attr(target_os = "none", no_main)]
#![deny(unsafe_op_in_unsafe_fn)]

use core::{
    cell::Cell,
    mem::size_of,
    task::{Context, Poll, Waker},
};
use hibana::{
    g,
    runtime::{
        SessionKitStorage,
        ids::SessionId,
        program::{RoleProgram, project},
        transport::{FrameHeader, Outgoing, PortOpen, ReceivedFrame, Transport, TransportError},
        wire::Payload,
    },
};
use hibana_wasip1_runtime::{
    ChoreoFsFiles, DEFAULT_GUEST_MEMORY_BYTES, GuestMemory, HibanaWasiGuestStorage,
    protocol::{self, PollReady, PollReadyRet},
};

type Files = ChoreoFsFiles<'static, 0>;
static mut MEMORY: [u8; DEFAULT_GUEST_MEMORY_BYTES] = [0; DEFAULT_GUEST_MEMORY_BYTES];
static mut STORAGE: HibanaWasiGuestStorage<'static, Files> = HibanaWasiGuestStorage::uninit();
static mut SLAB: [u8; 16 * 1024] = [0; 16 * 1024];
static mut QUEUE: Queue = Queue(Cell::new(None));
static mut KIT: SessionKitStorage<'static, &'static Queue> = SessionKitStorage::uninit();
const MODULE: &[u8] = include_bytes!(env!("WASI_RESOURCE_GUEST"));
#[cfg_attr(target_os = "none", unsafe(link_section = ".runtime_budget"))]
#[used]
static SIZES: [u32; 7] = [
    DEFAULT_GUEST_MEMORY_BYTES as u32,
    size_of::<HibanaWasiGuestStorage<'static, Files>>() as u32,
    size_of::<Files>() as u32,
    size_of::<protocol::PollOneoffReq>() as u32,
    size_of::<protocol::PollReadyRet>() as u32,
    size_of::<Queue>() as u32,
    size_of::<SessionKitStorage<'static, &'static Queue>>() as u32,
];
const _: () = assert!(
    DEFAULT_GUEST_MEMORY_BYTES + size_of::<HibanaWasiGuestStorage<'static, Files>>() <= 128 * 1024
);

struct Clock;
impl hibana_runtime::Driver for Clock {
    fn waker(&self) -> Waker {
        Waker::noop().clone()
    }
    fn wait(&mut self) {}
}

// One request followed by one reply: one transport-owned frame slot suffices.
// Byte capacity follows the existing 16-subscription ABI, including its tag.
const PAYLOAD_BYTES: usize = 1 + protocol::WASIP1_POLL_SUBSCRIPTION_CAPACITY * 48;
#[derive(Clone, Copy)]
struct Frame {
    header: FrameHeader,
    bytes: [u8; PAYLOAD_BYTES],
    len: usize,
}
struct Queue(Cell<Option<Frame>>);
struct Tx {
    session: SessionId,
    role: u8,
    lane: u8,
}
struct Rx {
    role: u8,
    lane: u8,
    current: Option<Frame>,
}
impl Transport for &Queue {
    type Tx<'a>
        = Tx
    where
        Self: 'a;
    type Rx<'a>
        = Rx
    where
        Self: 'a;
    fn open(&self, port: PortOpen) -> (Tx, Rx) {
        (
            Tx {
                session: port.session_id(),
                role: port.local_role(),
                lane: port.lane(),
            },
            Rx {
                role: port.local_role(),
                lane: port.lane(),
                current: None,
            },
        )
    }
    fn poll_send<'f>(
        &self,
        tx: &mut Tx,
        outgoing: Outgoing<'f>,
        _: &mut Context<'_>,
    ) -> Poll<Result<(), TransportError>> {
        if self.0.get().is_some() {
            return Poll::Pending;
        }
        let payload = outgoing.payload();
        let input = payload.as_bytes();
        if input.len() > PAYLOAD_BYTES {
            return Poll::Ready(Err(TransportError::Failed));
        }
        let mut bytes = [0; PAYLOAD_BYTES];
        bytes[..input.len()].copy_from_slice(input);
        let id = tx.session.raw().to_be_bytes();
        let label = outgoing.frame_label().raw().to_be_bytes();
        self.0.set(Some(Frame {
            header: FrameHeader::from_bytes([
                id[0],
                id[1],
                id[2],
                id[3],
                tx.lane,
                tx.role,
                outgoing.target_role(),
                label[0],
                label[1],
            ]),
            bytes,
            len: input.len(),
        }));
        Poll::Ready(Ok(()))
    }
    fn cancel_send(&self, _: &mut Tx) {}
    fn poll_recv<'a>(
        &'a self,
        rx: &'a mut Rx,
        _: &mut Context<'_>,
    ) -> Poll<Result<ReceivedFrame<'a>, TransportError>> {
        let Some(frame) = self.0.get() else {
            return Poll::Pending;
        };
        if frame.header.bytes()[6] != rx.role || frame.header.bytes()[4] != rx.lane {
            return Poll::Pending;
        }
        rx.current = self.0.take();
        let frame = rx.current.as_ref().expect("received frame");
        Poll::Ready(Ok(ReceivedFrame::framed(
            frame.header,
            Payload::new(&frame.bytes[..frame.len]),
        )))
    }
    fn requeue(&self, rx: &mut Rx) -> Result<(), TransportError> {
        if self.0.get().is_some() {
            return Err(TransportError::Failed);
        }
        self.0
            .set(Some(rx.current.take().ok_or(TransportError::Failed)?));
        Ok(())
    }
}

#[hibana_runtime::main(Clock)]
async fn run() -> Result<(), hibana_wasip1_runtime::exchange::ExchangeError> {
    // SAFETY: this one-shot fixture executes on one thread, accesses each static
    // only through these unique borrows, and retains all backing until exit.
    let (memory, storage, slab, queue, kit) = unsafe {
        (
            &mut *core::ptr::addr_of_mut!(MEMORY),
            &mut *core::ptr::addr_of_mut!(STORAGE),
            &mut *core::ptr::addr_of_mut!(SLAB),
            &*core::ptr::addr_of!(QUEUE),
            &mut *core::ptr::addr_of_mut!(KIT),
        )
    };
    let rv = kit
        .init()
        .rendezvous(slab, queue)
        .expect("bounded rendezvous");
    let source = g::seq(
        g::send::<0, 1, protocol::PollOneoffReqMsg>(),
        g::send::<1, 0, protocol::PollOneoffRetMsg>(),
    );
    let app_program: RoleProgram<0> = project(&source);
    let owner_program: RoleProgram<1> = project(&source);
    let app = rv
        .enter(SessionId::new(1), &app_program)
        .expect("app endpoint");
    let mut owner = rv
        .enter(SessionId::new(1), &owner_program)
        .expect("owner endpoint");
    let guest = storage.init(MODULE, GuestMemory::new(memory), ChoreoFsFiles::new(app))?;
    async {
        async {
            let (exit, _files) = guest.run().await?;
            assert_eq!(exit.status(), 0);
        };
        async {
            let received = owner.recv::<protocol::PollOneoffReqMsg>().await?;
            let subscriptions = received.0.subscriptions();
            assert_eq!(subscriptions.len(), 16);
            let mut events = [[0u8; 32]; 16];
            for (event, subscription) in events.iter_mut().zip(subscriptions) {
                event[..8].copy_from_slice(&subscription[..8]);
                event[10] = subscription[8];
            }
            let ready = PollReadyRet(PollReady::new(&events)?);
            owner.send::<protocol::PollOneoffRetMsg>(&ready).await?;
        };
        Ok(())
    }
    .await
}

#[cfg(not(target_os = "none"))]
fn main() {
    run().expect("16-interest Endpoint exchange");
    println!("16-subscription guest passed; host sizes: {SIZES:?}");
}
#[cfg(target_os = "none")]
#[unsafe(no_mangle)]
fn runtime_resource_entry() -> ! {
    run().expect("16-interest Endpoint exchange");
    loop {
        core::hint::spin_loop();
    }
}
#[cfg(target_os = "none")]
#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}
