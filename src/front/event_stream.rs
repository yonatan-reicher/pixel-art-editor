use crate::core::event::Event;
use futures::StreamExt;
use std::{
    io,
    sync::{Arc, mpsc},
    thread,
    time::Duration,
};

// ------ Helpers ----------------------------------------------------------------------------------

fn run_future_single_threaded<F: Future<Output = io::Result<()>>>(f: F) -> io::Result<()> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()?;
    runtime.block_on(f)?;
    Ok(())
}

// ------ Worker Thread ----------------------------------------------------------------------------

enum YieldEventResult {
    Ok,
    ReceiverClosed,
}

fn worker_thread_main<SenderClosed, F>(
    mut yield_event: impl FnMut(Event) -> YieldEventResult,
    mut sender_closed: SenderClosed,
) -> io::Result<()>
where
    SenderClosed: FnMut() -> F,
    F: Future<Output = ()>,
{
    run_future_single_threaded(async {
        let mut crossterm_event_stream = crossterm::event::EventStream::new();
        loop {
            let _delay = tokio::time::sleep(Duration::from_millis(100));
            tokio::select! {
                // () = delay => {
                //     // TODO: check if we are still active?
                // }
                () = sender_closed() => {
                    break
                }
                stream_read_result = crossterm_event_stream.next() => {
                    let crossterm_event = match stream_read_result {
                        None => break,
                        Some(event) => event?,
                    };
                    let event = match translate_event(crossterm_event) {
                        None => continue,
                        Some(event) => event,
                    };
                    match yield_event(event) {
                        YieldEventResult::Ok => continue,
                        YieldEventResult::ReceiverClosed => break,
                    }
                }
            };
        }
        Ok(())
    })
}

fn yield_event(event_sender: &mpsc::Sender<Event>) -> impl FnMut(Event) -> YieldEventResult {
    |event| match event_sender.send(event) {
        Ok(()) => YieldEventResult::Ok,
        Err(mpsc::SendError(..)) => YieldEventResult::ReceiverClosed,
    }
}

fn wait_for_sender_closed<'a>(
    sender_closed_notify: &'a tokio::sync::Notify,
) -> impl FnMut() -> tokio::sync::futures::Notified<'a> {
    || sender_closed_notify.notified()
}

fn start_worker_thread(
    event_sender: mpsc::Sender<Event>,
    sender_closed_notify: Arc<tokio::sync::Notify>,
) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        let result = worker_thread_main(
            yield_event(&event_sender),
            wait_for_sender_closed(&sender_closed_notify),
        );
        match result {
            Ok(()) => (),
            Err(err) => {
                let _ = event_sender.send(Event::Err(err));
            }
        }
    })
}

// ------ Event Stream -----------------------------------------------------------------------------

pub struct EventStream {
    thread_join_handle: thread::JoinHandle<()>,
    receiver: mpsc::Receiver<Event>,
    notify_sender_closed: Arc<tokio::sync::Notify>,
}

impl EventStream {
    pub fn new() -> Self {
        let (sender, receiver) = mpsc::channel();
        let notify_sender_closed = Arc::new(tokio::sync::Notify::new());
        let thread_join_handle = start_worker_thread(sender, notify_sender_closed.clone());
        Self {
            receiver,
            thread_join_handle,
            notify_sender_closed,
        }
    }

    pub fn next(&mut self) -> Event {
        match self.receiver.recv() {
            Ok(event) => event,
            Err(std::sync::mpsc::RecvError) => {
                panic!("cannot receive event - event-stream's worker-thread must have died");
            }
        }
    }

    pub fn close(self) {
        std::mem::forget(self.receiver);
        self.notify_sender_closed.notify_waiters();
        let _ = self.thread_join_handle.join();
    }
}

fn translate_event(e: crossterm::event::Event) -> Option<Event> {
    use crate::core::event;
    use crossterm::event::{Event as E, KeyModifiers};
    match e {
        E::Key(key_event) => Some(Event::KeyPress(event::KeyEvent {
            code: key_event.code,
            ctrl: key_event.modifiers.contains(KeyModifiers::CONTROL),
        })),
        _ => None,
        // E::FocusGained => todo!(),
        // E::FocusLost => todo!(),
        // E::Mouse(_) => todo!(),
        // E::Paste(_) => todo!(),
        // E::Resize(_, _) => todo!(),
    }
}
