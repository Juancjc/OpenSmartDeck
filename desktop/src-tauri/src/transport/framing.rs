const MAX_MESSAGE_BYTES: usize = 64 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Framed {
    Line(String),
    /// A line exceeded MAX_MESSAGE_BYTES; it was dropped without closing
    /// the connection. `length` is the number of bytes seen before the
    /// terminating `\n` (for logging), not the (unbounded) buffer size.
    Discarded { length: usize },
}

/// Incrementally reassembles `\n`-terminated NDJSON messages out of raw
/// socket reads, whether a message arrives fragmented across multiple
/// reads or multiple messages arrive concatenated in a single read.
pub struct LineFramer {
    buffer: Vec<u8>,
    pending_len: usize,
    overflowing: bool,
}

impl LineFramer {
    pub fn new() -> Self {
        Self { buffer: Vec::new(), pending_len: 0, overflowing: false }
    }

    pub fn feed(&mut self, bytes: &[u8]) -> Vec<Framed> {
        let mut out = Vec::new();
        for &b in bytes {
            if b == b'\n' {
                if self.overflowing {
                    out.push(Framed::Discarded { length: self.pending_len });
                } else {
                    out.push(Framed::Line(String::from_utf8_lossy(&self.buffer).into_owned()));
                }
                self.buffer.clear();
                self.pending_len = 0;
                self.overflowing = false;
                continue;
            }
            self.pending_len += 1;
            if self.pending_len > MAX_MESSAGE_BYTES {
                self.overflowing = true;
                self.buffer.clear();
            } else {
                self.buffer.push(b);
            }
        }
        out
    }
}

impl Default for LineFramer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_feed_with_one_complete_line() {
        let mut framer = LineFramer::new();
        let out = framer.feed(b"{\"type\":\"ping\"}\n");
        assert_eq!(out, vec![Framed::Line("{\"type\":\"ping\"}".to_string())]);
    }

    #[test]
    fn line_fragmented_across_multiple_feeds() {
        let mut framer = LineFramer::new();
        assert_eq!(framer.feed(b"{\"type\":\"pi"), vec![]);
        let out = framer.feed(b"ng\"}\n");
        assert_eq!(out, vec![Framed::Line("{\"type\":\"ping\"}".to_string())]);
    }

    #[test]
    fn multiple_lines_concatenated_in_one_feed() {
        let mut framer = LineFramer::new();
        let out = framer.feed(b"{\"type\":\"ping\"}\n{\"type\":\"pong\"}\n");
        assert_eq!(
            out,
            vec![
                Framed::Line("{\"type\":\"ping\"}".to_string()),
                Framed::Line("{\"type\":\"pong\"}".to_string()),
            ]
        );
    }

    #[test]
    fn oversized_line_is_discarded_without_breaking_subsequent_lines() {
        let mut framer = LineFramer::new();
        let huge = vec![b'x'; MAX_MESSAGE_BYTES + 10];
        let mut input = huge.clone();
        input.push(b'\n');
        input.extend_from_slice(b"{\"type\":\"ping\"}\n");

        let out = framer.feed(&input);
        assert_eq!(
            out,
            vec![
                Framed::Discarded { length: MAX_MESSAGE_BYTES + 10 },
                Framed::Line("{\"type\":\"ping\"}".to_string()),
            ]
        );
    }
}
