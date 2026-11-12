//! Borrowed test I/O: frames and wake handles only, no protocol state.
use core::{
    cell::Cell,
    task::{Context, Poll, Waker},
};
use hibana::runtime::{
    ids::SessionId,
    transport::{
        EndpointBinding, FrameHeader, Outgoing, PortOpen, ReceivedFrame, Transport, TransportError,
    },
    wire::Payload,
};
use std::{collections::VecDeque, vec::Vec};

pub(super) struct TransportQueue {
    state: Cell<Queues>,
    file_binding: EndpointBinding,
}
#[derive(Default)]
struct Queues {
    frames: VecDeque<Frame>,
    waiters: Vec<(u8, u8, Waker)>,
}
struct Frame {
    header: FrameHeader,
    bytes: Vec<u8>,
}
pub(super) struct Tx {
    session: SessionId,
    role: u8,
    lane: u8,
}
pub(super) struct Rx {
    role: u8,
    lane: u8,
    current: Option<Frame>,
}
impl TransportQueue {
    pub(super) fn new() -> Self {
        Self {
            state: Cell::new(Queues::default()),
            // SAFETY: this fixture owns one fresh physical file right. Every
            // runtime in the fixture borrows this same role-1 binding.
            file_binding: unsafe { EndpointBinding::new() },
        }
    }

    pub(super) fn is_drained(&self) -> bool {
        let state = self.state.take();
        let drained = state.frames.is_empty();
        self.state.set(state);
        drained
    }
}
impl Transport for &TransportQueue {
    fn initial_endpoint_binding(&self, _: SessionId, role: u8) -> Option<&EndpointBinding> {
        (role == 1).then_some(&self.file_binding)
    }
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
        let id = tx.session.raw().to_be_bytes();
        let label = outgoing.frame_label().raw().to_be_bytes();
        let header = FrameHeader::from_bytes([
            id[0],
            id[1],
            id[2],
            id[3],
            tx.lane,
            tx.role,
            outgoing.target_role(),
            label[0],
            label[1],
        ]);
        let mut state = self.state.take();
        let wake = state
            .waiters
            .iter()
            .position(|(role, lane, _)| *role == outgoing.target_role() && *lane == tx.lane)
            .map(|n| state.waiters.swap_remove(n).2);
        state.frames.push_back(Frame {
            header,
            bytes: outgoing.payload().as_bytes().to_vec(),
        });
        self.state.set(state);
        if let Some(waker) = wake {
            waker.wake();
        }
        Poll::Ready(Ok(()))
    }
    fn cancel_send(&self, _: &mut Tx) {}
    fn poll_recv<'a>(
        &'a self,
        rx: &'a mut Rx,
        cx: &mut Context<'_>,
    ) -> Poll<Result<ReceivedFrame<'a>, TransportError>> {
        rx.current = None;
        let mut state = self.state.take();
        let frame = state
            .frames
            .iter()
            .position(|f| f.header.bytes()[6] == rx.role && f.header.bytes()[4] == rx.lane)
            .and_then(|n| state.frames.remove(n));
        if frame.is_none() {
            if let Some(waiter) = state
                .waiters
                .iter_mut()
                .find(|(role, lane, _)| *role == rx.role && *lane == rx.lane)
            {
                waiter.2 = cx.waker().clone();
            } else {
                state.waiters.push((rx.role, rx.lane, cx.waker().clone()));
            }
        }
        self.state.set(state);
        rx.current = frame;
        match rx.current.as_ref() {
            Some(f) => Poll::Ready(Ok(ReceivedFrame::framed(f.header, Payload::new(&f.bytes)))),
            None => Poll::Pending,
        }
    }
    fn requeue(&self, rx: &mut Rx) -> Result<(), TransportError> {
        let frame = rx.current.take().ok_or(TransportError::Failed)?;
        let mut state = self.state.take();
        state.frames.push_front(frame);
        self.state.set(state);
        Ok(())
    }
}
