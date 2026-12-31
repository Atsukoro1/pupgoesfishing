//! Serves the game's files and runs the shared world.
//!
//! Settings come from the environment:
//!   PUP_ADDR  address to listen on   (default 127.0.0.1:8080)
//!   PUP_DB    saved games            (default data/pup.db)
//!   PUP_WEB   folder with the client (default web)

mod db;
mod game;

use axum::Router;
use axum::body::Bytes;
use axum::extract::State;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::http::HeaderValue;
use axum::http::header::CACHE_CONTROL;
use axum::middleware::map_response;
use axum::response::Response;
use axum::routing::any;
use axum::serve::ListenerExt;
use db::Db;
use game::{Game, TICK_MS};
use pup_shared::proto::{ClientMsg, MAX_CLIENT_FRAME, ServerMsg};
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tokio::sync::{mpsc, oneshot};
use tokio::time::{interval, timeout};
use tower_http::services::ServeDir;

const HELLO_WITHIN: Duration = Duration::from_secs(10);
const SEND_WITHIN: Duration = Duration::from_secs(10);
const PING_EVERY: Duration = Duration::from_secs(20);
/// Messages waiting for one player before the connection counts as stuck.
/// Whoever comes to a full lake is told about every pup and its toy at once.
const OUTBOX: usize = 1024;

enum Command {
    Join {
        out: mpsc::Sender<Bytes>,
        version: u8,
        code: String,
        name: String,
        reply: oneshot::Sender<Result<u32, String>>,
    },
    Message(u32, ClientMsg),
    Leave(u32),
}

/// Unix time that never jumps while the server runs.
struct Clock {
    started: Instant,
    unix_ms: u64,
}

impl Clock {
    fn new() -> Self {
        let unix = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
        Clock { started: Instant::now(), unix_ms: unix.as_millis() as u64 }
    }

    fn now(&self) -> u64 {
        self.unix_ms + self.started.elapsed().as_millis() as u64
    }
}

async fn run_world(mut game: Game, clock: Clock, mut inbox: mpsc::Receiver<Command>) {
    let mut ticks = interval(Duration::from_millis(TICK_MS));
    ticks.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    loop {
        tokio::select! {
            _ = ticks.tick() => game.tick(clock.now()),
            command = inbox.recv() => match command {
                Some(Command::Join { out, version, code, name, reply }) => {
                    let joined = game.join(out, version, &code, &name, clock.now());
                    // The browser may be gone already; then remove the player.
                    if let Err(Ok(id)) = reply.send(joined) {
                        game.leave(id, clock.now());
                    }
                }
                Some(Command::Message(id, msg)) => game.handle(id, msg, clock.now()),
                Some(Command::Leave(id)) => game.leave(id, clock.now()),
                None => break,
            },
            _ = stop_requested() => break,
        }
    }
    println!("saving {} player(s) and stopping", game.online());
    game.shut_down(clock.now());
}

async fn stop_requested() {
    use tokio::signal::unix::{SignalKind, signal};
    let mut term = signal(SignalKind::terminate()).expect("cannot listen for SIGTERM");
    tokio::select! {
        _ = tokio::signal::ctrl_c() => {}
        _ = term.recv() => {}
    }
}

/// Browsers must check for a newer file each time, or an updated server could
/// meet an old client. Unchanged files are still not sent again.
async fn ask_every_time(mut response: Response) -> Response {
    response.headers_mut().insert(CACHE_CONTROL, HeaderValue::from_static("no-cache"));
    response
}

async fn open_socket(State(world): State<mpsc::Sender<Command>>, ws: WebSocketUpgrade) -> Response {
    ws.max_message_size(MAX_CLIENT_FRAME)
        .max_frame_size(MAX_CLIENT_FRAME)
        .on_upgrade(move |socket| async move {
            let mut socket = socket;
            if let Some((id, outbox)) = say_hello(&mut socket, &world).await {
                talk(&mut socket, &world, id, outbox).await;
                let _ = world.send(Command::Leave(id)).await;
            }
            let _ = timeout(SEND_WITHIN, socket.send(Message::Close(None))).await;
        })
}

async fn send(socket: &mut WebSocket, bytes: Bytes) -> bool {
    matches!(timeout(SEND_WITHIN, socket.send(Message::Binary(bytes))).await, Ok(Ok(())))
}

async fn say_hello(
    socket: &mut WebSocket,
    world: &mpsc::Sender<Command>,
) -> Option<(u32, mpsc::Receiver<Bytes>)> {
    let first = timeout(HELLO_WITHIN, socket.recv()).await.ok()??.ok()?;
    let Message::Binary(frame) = first else { return None };
    // An older or newer client may send a hello this server cannot read in
    // full, but the version is always the second byte.
    let hello = ClientMsg::decode(&frame).or_else(|| match frame[..] {
        [0, version, ..] => {
            Some(ClientMsg::Hello { version, code: String::new(), name: String::new() })
        }
        _ => None,
    });
    let Some(ClientMsg::Hello { version, code, name }) = hello else { return None };
    let (out, outbox) = mpsc::channel(OUTBOX);
    let (reply, answer) = oneshot::channel();
    world.send(Command::Join { out, version, code, name, reply }).await.ok()?;
    match answer.await.ok()? {
        Ok(id) => Some((id, outbox)),
        Err(why) => {
            send(socket, ServerMsg::Refused(why).encode().into()).await;
            None
        }
    }
}

/// Passes messages both ways until either side is done.
async fn talk(
    socket: &mut WebSocket,
    world: &mpsc::Sender<Command>,
    id: u32,
    mut outbox: mpsc::Receiver<Bytes>,
) {
    let mut pings = interval(PING_EVERY);
    let mut heard = Instant::now();
    loop {
        tokio::select! {
            frame = socket.recv() => {
                heard = Instant::now();
                match frame {
                    Some(Ok(Message::Binary(bytes))) => {
                        let Some(msg) = ClientMsg::decode(&bytes) else { return };
                        if world.send(Command::Message(id, msg)).await.is_err() {
                            return;
                        }
                    }
                    Some(Ok(Message::Ping(_) | Message::Pong(_))) => {}
                    _ => return,
                }
            }
            bytes = outbox.recv() => {
                let Some(bytes) = bytes else { return };
                if !send(socket, bytes).await {
                    return;
                }
            }
            _ = pings.tick() => {
                // Browsers answer pings by themselves, also in background tabs.
                let alive = heard.elapsed() < PING_EVERY * 3;
                let ping = socket.send(Message::Ping(Bytes::new()));
                if !alive || !matches!(timeout(SEND_WITHIN, ping).await, Ok(Ok(()))) {
                    return;
                }
            }
        }
    }
}

fn setting(name: &str, default: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| default.to_string())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let addr = setting("PUP_ADDR", "127.0.0.1:8080");
    let db_path = PathBuf::from(setting("PUP_DB", "data/pup.db"));
    let web = setting("PUP_WEB", "web");

    if let Some(folder) = db_path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let mut seed = [0u8; 8];
    getrandom::fill(&mut seed)?;
    let clock = Clock::new();
    let game = Game::new(Db::open(&db_path)?, u64::from_le_bytes(seed), clock.now());

    let (world, inbox) = mpsc::channel(4096);
    let app = Router::new()
        .route("/ws", any(open_socket))
        .fallback_service(ServeDir::new(&web))
        .layer(map_response(ask_every_time))
        .with_state(world);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    println!("Pup goes fishing is running on http://{}", listener.local_addr()?);
    // Steps are tiny messages. Without this the system holds them back to send
    // several together, and everybody else walks in jumps.
    let listener = listener.tap_io(|connection| {
        let _ = connection.set_nodelay(true);
    });
    tokio::spawn(async move {
        if let Err(e) = axum::serve(listener, app).await {
            eprintln!("web server stopped: {e}");
        }
    });
    run_world(game, clock, inbox).await;
    Ok(())
}
