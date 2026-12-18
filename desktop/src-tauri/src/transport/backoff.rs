use std::time::Duration;

/// Reconnect backoff schedule per the design: 1s, 2s, 5s, then capped at
/// 10s forever (so a long-disconnected device keeps retrying, not
/// hammering `adb`/the socket).
pub fn backoff_delays() -> impl Iterator<Item = Duration> {
    let steps = [1u64, 2, 5];
    steps
        .into_iter()
        .chain(std::iter::repeat(10u64))
        .map(Duration::from_secs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_documented_schedule_then_caps_at_ten_seconds() {
        let delays: Vec<Duration> = backoff_delays().take(6).collect();
        assert_eq!(
            delays,
            vec![
                Duration::from_secs(1),
                Duration::from_secs(2),
                Duration::from_secs(5),
                Duration::from_secs(10),
                Duration::from_secs(10),
                Duration::from_secs(10),
            ]
        );
    }
}
