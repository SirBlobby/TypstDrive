use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use futures_util::stream::{SplitStream, Stream, StreamExt};
use futures_util::SinkExt;
use tokio::sync::{oneshot, Mutex};
use yrs::sync::protocol::{Message, MessageReader, SyncMessage};
use yrs::updates::decoder::DecoderV1;
use yrs::updates::encoder::Encode;
use yrs::{ReadTxn, Transact};
use yrs_axum::broadcast::BroadcastGroup;
use yrs_axum::ws::AxumSink;

use crate::realtime::presence::PresenceGuard;
use crate::realtime::relay;
use crate::AppState;

type SocketSink = Arc<Mutex<AxumSink>>;

const PING_INTERVAL: Duration = Duration::from_secs(25);

pub struct ClientConnection {
    pub state: AppState,
    pub room_id: String,
    pub user_id: Option<String>,
    pub read_only: bool,
    pub presence: PresenceGuard,
}

struct ViewerFilterStream {
    inner: SplitStream<axum::extract::ws::WebSocket>,
    connection: ClientConnection,
    stopped: Arc<AtomicBool>,
    edited: Arc<AtomicBool>,
}

fn contains_document_change(bytes: &[u8]) -> bool {
    let mut decoder = DecoderV1::from(bytes);
    MessageReader::new(&mut decoder).any(|message| {
        matches!(message, Ok(Message::Sync(SyncMessage::Update(_))))
    })
}

fn is_read_only_frame(bytes: &[u8]) -> bool {
    let mut decoder = DecoderV1::from(bytes);
    let mut saw_message = false;
    for message in MessageReader::new(&mut decoder) {
        match message {
            Ok(Message::Sync(SyncMessage::SyncStep1(_))) | Ok(Message::Awareness(_)) | Ok(Message::AwarenessQuery) => {
                saw_message = true;
            }
            _ => return false,
        }
    }
    saw_message
}

impl Stream for ViewerFilterStream {
    type Item = Result<Vec<u8>, yrs::sync::Error>;

    fn poll_next(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Option<Self::Item>> {
        loop {
            if self.stopped.load(Ordering::SeqCst) {
                return std::task::Poll::Ready(None);
            }
            match futures_util::ready!(std::pin::Pin::new(&mut self.inner).poll_next(cx)) {
                Some(Ok(axum::extract::ws::Message::Binary(bytes))) => {
                    let connection = &self.connection;
                    if (connection.read_only && !is_read_only_frame(&bytes)) || !connection.presence.allows(&bytes) {
                        continue;
                    }
                    if let Some(user_id) = connection.user_id.as_deref().filter(|_| contains_document_change(&bytes)) {
                        crate::drive::activity::note_live_edit(&connection.room_id, user_id);
                        self.edited.store(true, Ordering::SeqCst);
                    }
                    relay::forward_client_frame(&self.connection.state, &self.connection.room_id, &bytes);
                    return std::task::Poll::Ready(Some(Ok(bytes.to_vec())));
                }
                Some(Ok(axum::extract::ws::Message::Close(_))) | None => return std::task::Poll::Ready(None),
                Some(Ok(_)) => continue,
                Some(Err(e)) => return std::task::Poll::Ready(Some(Err(yrs::sync::Error::Other(Box::new(e))))),
            }
        }
    }
}

async fn ask_for_missing_edits(broadcast: &BroadcastGroup, sink: &SocketSink) {
    let state_vector = broadcast.awareness().read().await.doc().transact().state_vector();
    let request = Message::Sync(SyncMessage::SyncStep1(state_vector)).encode_v1();
    let _ = sink.lock().await.send(request).await;
}

async fn keep_alive(sink: SocketSink) {
    let mut interval = tokio::time::interval(PING_INTERVAL);
    interval.tick().await;
    loop {
        interval.tick().await;
        let ping = axum::extract::ws::Message::Ping(Vec::new().into());
        if sink.lock().await.0.send(ping).await.is_err() {
            return;
        }
    }
}

pub enum Ending {
    Closed,
    Revoked,
}

pub struct Served {
    pub ending: Ending,
    pub edited: bool,
}

pub async fn serve(
    socket: axum::extract::ws::WebSocket,
    broadcast: Arc<BroadcastGroup>,
    connection: ClientConnection,
    revoked: oneshot::Receiver<()>,
) -> Served {
    let room_id = connection.room_id.clone();
    let (sink, stream) = socket.split();
    let sink: SocketSink = Arc::new(Mutex::new(AxumSink(sink)));
    let stopped = Arc::new(AtomicBool::new(false));
    let edited = Arc::new(AtomicBool::new(false));

    ask_for_missing_edits(&broadcast, &sink).await;

    let filtered_stream = ViewerFilterStream { inner: stream, connection, stopped: stopped.clone(), edited: edited.clone() };
    let subscription = broadcast.subscribe(sink.clone(), filtered_stream);
    let ending = tokio::select! {
        result = subscription.completed() => {
            if let Err(e) = result {
                tracing::debug!("collaboration socket for {room_id} closed: {e}");
            }
            Ending::Closed
        }
        _ = revoked => Ending::Revoked,
        _ = keep_alive(sink.clone()) => Ending::Closed,
    };

    stopped.store(true, Ordering::SeqCst);
    let _ = sink.lock().await.close().await;

    Served { ending, edited: edited.load(Ordering::SeqCst) }
}
