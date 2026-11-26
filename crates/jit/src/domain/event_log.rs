//! Pure parsing for the append-only event log.

use super::event_catalog::EventTag;
use super::Event;

/// Structural failure while reading a known event-log record.
#[derive(Debug, thiserror::Error)]
pub enum EventLogError {
    /// A newline-terminated line is not JSON.
    #[error("invalid event JSON on line {line}: {source}")]
    InvalidJson {
        /// One-based physical line number.
        line: usize,
        /// JSON parser failure.
        #[source]
        source: serde_json::Error,
    },
    /// A syntactically valid record lacks its tag.
    #[error("event line {line} is missing a string type")]
    MissingType {
        /// One-based physical line number.
        line: usize,
    },
    /// A record's tag is outside the current vocabulary.
    #[error("unknown event tag '{tag}' on line {line}")]
    UnknownTag {
        /// One-based physical line number.
        line: usize,
        /// The tag the record carries.
        tag: String,
    },
    /// A current-vocabulary record does not match its typed event shape.
    #[error("invalid known event on line {line}: {source}")]
    InvalidKnownEvent {
        /// One-based physical line number.
        line: usize,
        /// Typed deserialization failure.
        #[source]
        source: serde_json::Error,
    },
}

/// Parse the event log, skipping blank lines.
///
/// A final line without a terminating newline is an uncommitted append, which
/// the next append overwrites, so it is ignored whatever it holds. Every other
/// line must be a well-formed record of the current vocabulary.
///
/// # Errors
///
/// Names the first line that is not such a record.
pub fn parse_known_events(contents: &[u8]) -> Result<Vec<Event>, EventLogError> {
    contents
        .split_inclusive(|byte| *byte == b'\n')
        .enumerate()
        .filter(|(_, line)| line.ends_with(b"\n") && !line.trim_ascii().is_empty())
        .map(|(offset, record)| parse_record(offset + 1, record))
        .collect()
}

fn parse_record(line: usize, record: &[u8]) -> Result<Event, EventLogError> {
    decode_record(record).map_err(|fault| match fault {
        EventRecordError::InvalidJson(source) => EventLogError::InvalidJson { line, source },
        EventRecordError::MissingType => EventLogError::MissingType { line },
        EventRecordError::UnknownTag(tag) => EventLogError::UnknownTag { line, tag },
        EventRecordError::InvalidKnownEvent(source) => {
            EventLogError::InvalidKnownEvent { line, source }
        }
    })
}

/// Why one record is not an event of the current vocabulary, wherever it sits.
#[derive(Debug, thiserror::Error)]
pub enum EventRecordError {
    /// The record is not JSON.
    #[error("not JSON: {0}")]
    InvalidJson(#[source] serde_json::Error),
    /// The record lacks a string `type`.
    #[error("missing a string type")]
    MissingType,
    /// The record's tag is outside the current vocabulary.
    #[error("unknown event tag '{0}'")]
    UnknownTag(String),
    /// A current-vocabulary record does not match its typed shape.
    #[error("invalid known event: {0}")]
    InvalidKnownEvent(#[source] serde_json::Error),
}

fn decode_record(record: &[u8]) -> Result<Event, EventRecordError> {
    let value: serde_json::Value =
        serde_json::from_slice(record).map_err(EventRecordError::InvalidJson)?;
    let tag = value
        .as_object()
        .and_then(|object| object.get("type"))
        .and_then(serde_json::Value::as_str)
        .ok_or(EventRecordError::MissingType)?;
    if !EventTag::ALL.iter().any(|known| known.as_str() == tag) {
        return Err(EventRecordError::UnknownTag(tag.to_owned()));
    }
    serde_json::from_value(value).map_err(EventRecordError::InvalidKnownEvent)
}

/// A position in the event log: the byte offset at which a committed record
/// starts. A page read before it holds only older records.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize)]
#[serde(transparent)]
pub struct EventCursor(u64);

impl EventCursor {
    /// The byte offset this cursor names.
    pub fn offset(self) -> u64 {
        self.0
    }
}

impl std::fmt::Display for EventCursor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

/// A cursor that is not a decimal byte offset.
#[derive(Debug, thiserror::Error)]
#[error("event cursor '{0}' is not a byte offset")]
pub struct EventCursorParseError(String);

impl std::str::FromStr for EventCursor {
    type Err = EventCursorParseError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        text.bytes()
            .all(|byte| byte.is_ascii_digit())
            .then(|| text.parse().ok())
            .flatten()
            .map(Self)
            .ok_or_else(|| EventCursorParseError(text.to_owned()))
    }
}

/// The newest records before a position, newest first, and the cursor of the
/// next older page; `next` is `None` once the page reaches the log's start.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct EventPage {
    /// The page's events, newest first.
    pub events: Vec<Event>,
    /// Where the next older page ends, if any record precedes this page.
    pub next: Option<EventCursor>,
}

/// Why a page of the event log could not be read.
#[derive(Debug, thiserror::Error)]
pub enum EventPageError {
    /// The cursor is not the start of a committed record of this log.
    #[error("event cursor {0} is not the start of a committed record")]
    Cursor(EventCursor),
    /// A committed record in the page is not an event of the current vocabulary.
    #[error("invalid event record at byte {offset}: {source}")]
    Record {
        /// Byte offset of the record.
        offset: u64,
        /// What is wrong with it.
        #[source]
        source: EventRecordError,
    },
    /// The log could not be read.
    #[error("failed to read the event log: {0}")]
    Read(#[source] std::io::Error),
}

/// Bytes a page read asks the log for at a time.
pub const EVENT_PAGE_WINDOW: u64 = 16 * 1024;

/// The newest `limit` committed records before `before` (before the log's
/// committed end when `None`) of a log `length` bytes long, read through
/// `read(start, len)` backwards in [`EVENT_PAGE_WINDOW`] steps from that end.
///
/// The bytes read are bounded by the page's records and one torn final line,
/// never by the log's length (`@/charter/D-19`). As in [`parse_known_events`],
/// a final line without its newline is an uncommitted append and is skipped,
/// and blank lines hold no record.
///
/// # Errors
///
/// [`EventPageError::Cursor`] for a `before` that is not the start of a
/// committed record, [`EventPageError::Record`] for a page record outside the
/// current vocabulary, and [`EventPageError::Read`] for a failed read.
pub fn read_event_page(
    length: u64,
    limit: usize,
    before: Option<EventCursor>,
    mut read: impl FnMut(u64, u64) -> std::io::Result<Vec<u8>>,
) -> Result<EventPage, EventPageError> {
    let mut read = |start: u64, len: u64| read(start, len).map_err(EventPageError::Read);
    let end = match before {
        Some(cursor) => {
            let at = cursor.offset();
            let boundary = at == 0 || (at <= length && read(at - 1, 1)? == b"\n");
            if !boundary {
                return Err(EventPageError::Cursor(cursor));
            }
            at
        }
        None => committed_end(length, &mut read)?,
    };
    // Grow a window back from `end` until it holds `limit` whole records or reaches the start.
    let (mut start, mut window) = (end, Vec::new());
    while start > 0 && whole_records(start, &window).count() < limit {
        let from = start.saturating_sub(EVENT_PAGE_WINDOW);
        let mut earlier = read(from, start - from)?;
        earlier.extend_from_slice(&window);
        (start, window) = (from, earlier);
    }
    let records = whole_records(start, &window).collect::<Vec<_>>();
    let page = &records[records.len().saturating_sub(limit)..];
    let events = page
        .iter()
        .rev()
        .map(|&(offset, record)| {
            decode_record(record).map_err(|source| EventPageError::Record { offset, source })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let oldest = page.first().map_or(end, |&(offset, _)| offset);
    let older = records.len() > page.len() || start > 0;
    Ok(EventPage {
        events,
        next: (older && oldest > 0).then_some(EventCursor(oldest)),
    })
}

/// The end of the log's last newline-terminated line, found backwards from `length`.
fn committed_end(
    length: u64,
    read: &mut impl FnMut(u64, u64) -> Result<Vec<u8>, EventPageError>,
) -> Result<u64, EventPageError> {
    let mut end = length;
    while end > 0 {
        let from = end.saturating_sub(EVENT_PAGE_WINDOW);
        if let Some(newline) = read(from, end - from)?
            .iter()
            .rposition(|byte| *byte == b'\n')
        {
            return Ok(from + newline as u64 + 1);
        }
        end = from;
    }
    Ok(0)
}

/// The non-blank lines of `window`, which starts at byte `start` and ends at a
/// line boundary, with their offsets, oldest first. Unless `window` starts the
/// log, its first line may be cut and is left out.
fn whole_records(start: u64, window: &[u8]) -> impl Iterator<Item = (u64, &[u8])> {
    window
        .split_inclusive(|byte| *byte == b'\n')
        .scan(start, |offset, line| {
            let at = *offset;
            *offset += line.len() as u64;
            Some((at, line))
        })
        .skip(usize::from(start > 0))
        .filter(|(_, line)| !line.trim_ascii().is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(event: &Event) -> String {
        serde_json::to_string(event).expect("a sample serializes")
    }

    #[test]
    fn test_parse_known_events_ignores_an_unterminated_final_line_and_rejects_a_malformed_middle_line(
    ) {
        let committed = EventTag::ALL[0].sample();
        let prefix = format!("{}\n", line(&committed));
        let complete_record = line(&EventTag::ALL[1].sample());
        let unterminated_final_lines = [
            b"{\"torn\":".as_slice(),
            complete_record.as_bytes(),
            b"{\"type\":\"retired_event\"}",
            // A write torn inside a multi-byte character.
            b"{\"title\":\"\xC3",
        ];
        for fragment in unterminated_final_lines {
            let log = [prefix.as_bytes(), fragment].concat();
            assert_eq!(
                parse_known_events(&log).unwrap(),
                std::slice::from_ref(&committed),
                "fragment {:?}",
                String::from_utf8_lossy(fragment)
            );
        }

        for fragment in [b"{\"torn\":".as_slice(), b"{\"title\":\"\xC3"] {
            let log = [fragment, b"\n", prefix.as_bytes()].concat();
            assert!(
                matches!(
                    parse_known_events(&log),
                    Err(EventLogError::InvalidJson { line: 1, .. })
                ),
                "fragment {:?}",
                String::from_utf8_lossy(fragment)
            );
        }
    }

    #[test]
    fn test_parse_known_events_skips_blank_lines_and_names_the_line_of_a_malformed_record() {
        let event = line(&EventTag::ALL[0].sample());
        let log = |bad: &str| format!("\n{event}\n  \n{bad}\n{event}\n").into_bytes();
        let line_of = |error: EventLogError| match error {
            EventLogError::InvalidJson { line, .. }
            | EventLogError::MissingType { line }
            | EventLogError::UnknownTag { line, .. }
            | EventLogError::InvalidKnownEvent { line, .. } => line,
        };

        assert_eq!(parse_known_events(log("").as_slice()).unwrap().len(), 2);
        for bad in [
            "{not-json}",
            "{}",
            "{\"type\":\"retired_event\"}",
            "{\"type\":\"issue_created\"}",
        ] {
            assert_eq!(
                parse_known_events(&log(bad)).map_err(line_of).unwrap_err(),
                4,
                "record {bad}"
            );
        }
    }

    /// REQ-03: the log reader retains every record of the current vocabulary,
    /// so a newly cataloged tag is read back rather than silently dropped.
    #[test]
    fn test_parse_known_events_retains_every_cataloged_tag() {
        let samples: Vec<Event> = EventTag::ALL.iter().map(|tag| tag.sample()).collect();
        let log = samples
            .iter()
            .map(|event| format!("{}\n", line(event)))
            .collect::<String>();

        assert_eq!(parse_known_events(log.as_bytes()).unwrap(), samples);
    }

    /// A log of `count` records cycling through the vocabulary's samples,
    /// with `tail` appended.
    fn sample_log(count: usize, tail: &[u8]) -> Vec<u8> {
        let lines = EventTag::ALL
            .iter()
            .map(|tag| format!("{}\n", line(&tag.sample())))
            .collect::<Vec<_>>();
        let mut log = (0..count)
            .map(|i| lines[i % lines.len()].as_str())
            .collect::<String>()
            .into_bytes();
        log.extend_from_slice(tail);
        log
    }

    /// Reads `log` as a page reader does, adding the bytes it asks for to `read`.
    fn page(
        log: &[u8],
        limit: usize,
        before: Option<EventCursor>,
        read: &mut u64,
    ) -> Result<EventPage, EventPageError> {
        read_event_page(log.len() as u64, limit, before, |start, len| {
            *read += len;
            Ok(log[start as usize..(start + len) as usize].to_vec())
        })
    }

    #[test]
    fn test_read_event_page_pages_back_through_every_committed_record_newest_first() {
        for tail in [b"".as_slice(), b"{\"torn\":", b"\n  \n"] {
            let log = sample_log(400, tail);
            let committed = parse_known_events(&log).unwrap();
            for limit in [1, 7, 150, 1000] {
                let (mut seen, mut before, mut read) = (Vec::new(), None, 0);
                loop {
                    let page = page(&log, limit, before, &mut read).unwrap();
                    assert!(page.events.len() <= limit);
                    seen.extend(page.events);
                    match page.next {
                        Some(next) => before = Some(next),
                        None => break,
                    }
                }
                let newest_first = committed.iter().rev().cloned().collect::<Vec<_>>();
                assert_eq!(seen, newest_first, "limit {limit}, tail {tail:?}");
            }
        }
    }

    #[test]
    fn test_read_event_page_refuses_a_cursor_that_does_not_start_a_committed_record() {
        let log = sample_log(3, b"{\"torn\":");
        let first = log.iter().position(|byte| *byte == b'\n').unwrap() as u64 + 1;
        let committed = log.iter().rposition(|byte| *byte == b'\n').unwrap() as u64 + 1;
        for bad in [
            1,
            first - 1,
            first + 1,
            committed + 2,
            log.len() as u64 + 10,
        ] {
            assert!(
                matches!(
                    page(&log, 5, Some(EventCursor(bad)), &mut 0),
                    Err(EventPageError::Cursor(_))
                ),
                "cursor {bad}"
            );
        }
        let start = page(&log, 5, Some(EventCursor(0)), &mut 0).unwrap();
        assert_eq!((start.events.len(), start.next), (0, None));
        assert_eq!(
            page(&log, 5, Some(EventCursor(first)), &mut 0)
                .unwrap()
                .events
                .len(),
            1
        );
        assert!("12x".parse::<EventCursor>().is_err() && "-1".parse::<EventCursor>().is_err());
        assert_eq!("42".parse::<EventCursor>().unwrap(), EventCursor(42));
    }

    #[test]
    fn test_read_event_page_names_a_malformed_record_in_the_page_and_reads_no_further() {
        let bad = b"{\"type\":\"retired_event\"}\n";
        let log = [bad.as_slice(), &sample_log(200, b"")].concat();

        assert_eq!(page(&log, 10, None, &mut 0).unwrap().events.len(), 10);
        let error = page(&log, 1000, None, &mut 0).unwrap_err();
        assert!(
            matches!(
                error,
                EventPageError::Record {
                    offset: 0,
                    source: EventRecordError::UnknownTag(_)
                }
            ),
            "{error}"
        );
    }

    /// `@/inv/history-independent-cost`: a page's bytes do not grow with the log.
    #[test]
    fn test_read_event_page_reads_the_same_bytes_from_a_log_ten_times_longer() {
        let bytes_for = |count: usize, before: bool| {
            let log = sample_log(count, b"{\"torn\":");
            let mut read = 0;
            let head = page(&log, 50, None, &mut 0).unwrap();
            let cursor = before.then_some(head.next.unwrap());
            page(&log, 50, cursor, &mut read).unwrap();
            read
        };
        for before in [false, true] {
            assert_eq!(
                bytes_for(2_000, before),
                bytes_for(20_000, before),
                "before {before}"
            );
            assert!(bytes_for(2_000, before) <= 2 * EVENT_PAGE_WINDOW + 50 * 4096);
        }
    }
}
