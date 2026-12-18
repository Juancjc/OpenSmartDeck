use crate::protocol::Message;
use crate::transport::backoff::backoff_delays;
use crate::transport::connection::DeviceConnection;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::mpsc;

const HEARTBEAT_INTERVAL: Duration = Duration::from_secs(5);
const DEAD_AFTER: Duration = Duration::from_secs(10); // 2 missed heartbeats

/// Pure decision: is the connection dead given how long it's been since
/// the last pong? Separated from the async loop so it's unit-testable.
pub fn is_dead(last_pong: Instant, now: Instant) -> bool {
    now.duration_since(last_pong) > DEAD_AFTER
}

/// Owns one device's connection for the lifetime of the app (or until
/// `cancel` is set): connects, sends periodic pings, watches for the
/// connection going dead, and reconnects with backoff — re-running `adb
/// forward` each time, since it's idempotent and the device may have
/// re-paired on a new USB session.
pub async fn supervise_device(
    adb_path: PathBuf,
    serial: String,
    host_port: u16,
    inbound_tx: mpsc::UnboundedSender<Message>,
    cancel: Arc<AtomicBool>,
) {
    let mut backoff = backoff_delays();

    while !cancel.load(Ordering::Relaxed) {
        let connection = match DeviceConnection::connect(adb_path.clone(), serial.clone(), host_port).await {
            Ok(c) => c,
            Err(e) => {
                eprintln!("transport[{serial}]: connect failed: {e}");
                tokio::time::sleep(backoff.next().unwrap()).await;
                continue;
            }
        };
        backoff = backoff_delays(); // reset after a successful connect

        let DeviceConnection { mut inbound, outbound, last_pong } = connection;
        let mut heartbeat = tokio::time::interval(HEARTBEAT_INTERVAL);

        loop {
            if cancel.load(Ordering::Relaxed) {
                return;
            }
            tokio::select! {
                _ = heartbeat.tick() => {
                    if outbound.send(Message::Ping).is_err() {
                        break; // write side died; fall through to reconnect
                    }
                    let last = *last_pong.lock().unwrap();
                    if is_dead(last, Instant::now()) {
                        eprintln!("transport[{serial}]: heartbeat timeout, reconnecting");
                        break;
                    }
                }
                maybe_msg = inbound.recv() => {
                    match maybe_msg {
                        // Ping/Pong are transport plumbing (DeviceConnection
                        // already used Pong to update last_pong above); the
                        // app layer only cares about Hello/Config/Sensors.
                        Some(Message::Ping) | Some(Message::Pong) => {}
                        Some(msg) => {
                            if inbound_tx.send(msg).is_err() {
                                return; // app shutting down
                            }
                        }
                        None => break, // read task ended; connection broken
                    }
                }
            }
        }
        // Connection ended (break above); adb::run("forward", ...) will be
        // re-issued by the next DeviceConnection::connect call before the
        // loop retries, per the idempotent-forward constraint.
        if !cancel.load(Ordering::Relaxed) {
            tokio::time::sleep(backoff.next().unwrap()).await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alive_right_after_a_pong() {
        let now = Instant::now();
        assert!(!is_dead(now, now));
    }

    #[test]
    fn dead_after_two_missed_heartbeats() {
        let last_pong = Instant::now() - Duration::from_secs(11);
        assert!(is_dead(last_pong, Instant::now()));
    }

    #[test]
    fn alive_within_the_grace_window() {
        let last_pong = Instant::now() - Duration::from_secs(9);
        assert!(!is_dead(last_pong, Instant::now()));
    }
}
