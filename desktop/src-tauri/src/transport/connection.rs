use crate::adb;
use crate::protocol::Message;
use crate::transport::framing::{Framed, LineFramer};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::mpsc;

const DEVICE_PORT: u16 = 18765;
const CONNECT_RETRY_ATTEMPTS: u32 = 10;
const CONNECT_RETRY_DELAY: Duration = Duration::from_millis(500);

pub struct DeviceConnection {
    pub inbound: mpsc::UnboundedReceiver<Message>,
    pub outbound: mpsc::UnboundedSender<Message>,
    pub last_pong: Arc<Mutex<Instant>>,
}

impl DeviceConnection {
    /// Re-issues `adb forward` (idempotent — safe to call again on an
    /// existing forward) then connects to the freshly-forwarded host port,
    /// retrying briefly since the device-side listener may not be up the
    /// instant `am start` returns.
    pub async fn connect(adb_path: PathBuf, serial: String, host_port: u16) -> std::io::Result<Self> {
        let forward_spec = format!("tcp:{host_port}");
        let device_spec = format!("tcp:{DEVICE_PORT}");
        adb::run(&adb_path, &serial, &["forward", &forward_spec, &device_spec])?;

        let mut last_err = None;
        let mut stream = None;
        for _ in 0..CONNECT_RETRY_ATTEMPTS {
            match TcpStream::connect(("127.0.0.1", host_port)).await {
                Ok(s) => {
                    stream = Some(s);
                    break;
                }
                Err(e) => {
                    last_err = Some(e);
                    tokio::time::sleep(CONNECT_RETRY_DELAY).await;
                }
            }
        }
        let stream = match stream {
            Some(s) => s,
            None => return Err(last_err.unwrap()),
        };

        let (mut read_half, mut write_half) = stream.into_split();
        let (inbound_tx, inbound_rx) = mpsc::unbounded_channel::<Message>();
        let (outbound_tx, mut outbound_rx) = mpsc::unbounded_channel::<Message>();
        let last_pong = Arc::new(Mutex::new(Instant::now()));
        let last_pong_writer = last_pong.clone();

        tokio::spawn(async move {
            let mut framer = LineFramer::new();
            let mut buf = [0u8; 4096];
            loop {
                match read_half.read(&mut buf).await {
                    Ok(0) | Err(_) => break, // connection closed/broken; reconnect supervisor handles it
                    Ok(n) => {
                        for framed in framer.feed(&buf[..n]) {
                            match framed {
                                Framed::Line(line) => match serde_json::from_str::<Message>(&line) {
                                    Ok(msg) => {
                                        if matches!(msg, Message::Pong) {
                                            // Update heartbeat liveness AND forward it on
                                            // `inbound` — the supervisor (Task 7) filters
                                            // Ping/Pong back out before anything reaches the
                                            // app layer, but surfacing it here lets lower-level
                                            // callers (e.g. Task 14's integration test) observe
                                            // the heartbeat exchange directly.
                                            *last_pong_writer.lock().unwrap() = Instant::now();
                                        }
                                        if inbound_tx.send(msg).is_err() {
                                            return; // receiver dropped; stop reading
                                        }
                                    }
                                    Err(e) => {
                                        eprintln!("transport: discarding unparseable line: {e}");
                                    }
                                },
                                Framed::Discarded { length } => {
                                    eprintln!("transport: discarded oversized message ({length} bytes)");
                                }
                            }
                        }
                    }
                }
            }
        });

        tokio::spawn(async move {
            while let Some(msg) = outbound_rx.recv().await {
                let Ok(mut json) = serde_json::to_string(&msg) else { continue };
                json.push('\n');
                if write_half.write_all(json.as_bytes()).await.is_err() {
                    return; // connection broken; reconnect supervisor handles it
                }
            }
        });

        Ok(DeviceConnection { inbound: inbound_rx, outbound: outbound_tx, last_pong })
    }
}
