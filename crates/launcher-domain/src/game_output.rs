//! Readable game output.
//!
//! Minecraft 1.7 and some neighbours write their log to standard output as log4j XML events,
//! one event spread over several lines:
//!
//! ```text
//!   <log4j:Event logger="bao" timestamp="1796126984021" level="INFO" thread="main">
//!     <log4j:Message><![CDATA[Setting user: Dev]]></log4j:Message>
//!   </log4j:Event>
//! ```
//!
//! [`Log4jXmlDecoder`] turns each event into the lines a person reads (`[INFO] Setting user:
//! Dev`) and passes every other line through unchanged, so newer versions, which already print
//! plain text, are not affected. It needs no XML library: it only understands what log4j writes.

/// Most bytes of one event kept while waiting for its end. A bigger one is shown as it
/// arrived, so a broken event can never grow the buffer without limit.
pub const MAX_EVENT_BYTES: usize = 128 * 1024;

/// Longest level name accepted (`WARN`, `ERROR`, `FATAL`…); anything else is not a level.
const MAX_LEVEL_LENGTH: usize = 8;

const EVENT_TAG: &str = "log4j:Event";
const MESSAGE_TAG: &str = "log4j:Message";
const THROWABLE_TAG: &str = "log4j:Throwable";
const CDATA_OPEN: &str = "<![CDATA[";
const CDATA_CLOSE: &str = "]]>";

/// Rewrites log4j XML events as readable lines, one output line at a time.
///
/// Feed it every standard output line with [`push`](Self::push), in order, and call
/// [`finish`](Self::finish) when the game ends.
#[derive(Debug, Default)]
pub struct Log4jXmlDecoder {
    event: Option<Event>,
}

impl Log4jXmlDecoder {
    /// A decoder that is not inside an event.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Takes the next output line and returns the lines to show for it: the line itself when
    /// it is not part of an event, nothing while an event is still open, and the whole decoded
    /// event when this line closes it.
    pub fn push(&mut self, line: &str) -> Vec<String> {
        if self.event.is_none() && !starts_an_event(line) {
            return vec![line.to_owned()];
        }
        let event = self.event.get_or_insert_with(Event::default);
        event.keep_raw(line);
        if event.raw_bytes > MAX_EVENT_BYTES {
            return self.finish();
        }
        if !event.read(line) {
            return Vec::new();
        }
        self.event.take().map(Event::into_lines).unwrap_or_default()
    }

    /// Ends the output. An event that never closed is returned as it arrived.
    pub fn finish(&mut self) -> Vec<String> {
        self.event.take().map(|event| event.raw).unwrap_or_default()
    }
}

fn starts_an_event(line: &str) -> bool {
    line.trim_start()
        .strip_prefix('<')
        .is_some_and(|tag| tag.starts_with(EVENT_TAG))
}

/// Which element's text is being read.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum Section {
    #[default]
    Outside,
    Message,
    Throwable,
}

/// An event that has started and not closed yet.
#[derive(Debug, Default)]
struct Event {
    level: Option<String>,
    message: String,
    throwable: String,
    section: Section,
    in_cdata: bool,
    raw: Vec<String>,
    raw_bytes: usize,
}

impl Event {
    fn keep_raw(&mut self, line: &str) {
        self.raw_bytes += line.len();
        self.raw.push(line.to_owned());
    }

    /// Reads one line of the event. Returns whether the line closed it.
    fn read(&mut self, line: &str) -> bool {
        if self.in_cdata {
            // The line break inside a CDATA section is part of the text.
            self.append("\n");
        }
        let mut rest = line;
        loop {
            if self.in_cdata {
                let Some(end) = rest.find(CDATA_CLOSE) else {
                    self.append(rest);
                    return false;
                };
                self.append(&rest[..end]);
                self.in_cdata = false;
                rest = &rest[end + CDATA_CLOSE.len()..];
                continue;
            }
            let Some(open) = rest.find('<') else {
                self.append_text(rest);
                return false;
            };
            self.append_text(&rest[..open]);
            rest = &rest[open..];
            if let Some(after) = rest.strip_prefix(CDATA_OPEN) {
                self.in_cdata = true;
                rest = after;
                continue;
            }
            // A tag cut by a line break is not something log4j writes: ignore the rest.
            let Some(close) = rest.find('>') else {
                return false;
            };
            let tag = &rest[1..close];
            rest = &rest[close + 1..];
            if self.read_tag(tag) {
                return true;
            }
        }
    }

    /// Reads a tag (without `<` and `>`). Returns whether it closes the event.
    fn read_tag(&mut self, tag: &str) -> bool {
        match tag.split_whitespace().next().unwrap_or_default() {
            EVENT_TAG => self.level = level_of(tag),
            MESSAGE_TAG => self.section = Section::Message,
            THROWABLE_TAG => self.section = Section::Throwable,
            "/log4j:Message" | "/log4j:Throwable" => self.section = Section::Outside,
            "/log4j:Event" => return true,
            _ => {}
        }
        false
    }

    fn append(&mut self, text: &str) {
        match self.section {
            Section::Message => self.message.push_str(text),
            Section::Throwable => self.throwable.push_str(text),
            Section::Outside => {}
        }
    }

    /// Text outside CDATA, which log4j can write with the XML entities (and the indentation
    /// between tags, which is not part of anything).
    fn append_text(&mut self, text: &str) {
        if !text.trim().is_empty() {
            self.append(&unescape(text));
        }
    }

    fn into_lines(self) -> Vec<String> {
        let mut message = self.message.lines();
        let first = message.next().unwrap_or_default();
        let head = match self.level {
            Some(level) if first.is_empty() => format!("[{level}]"),
            Some(level) => format!("[{level}] {first}"),
            None => first.to_owned(),
        };
        std::iter::once(head)
            .chain(message.map(str::to_owned))
            .chain(self.throwable.lines().map(str::to_owned))
            .collect()
    }
}

/// The `level` attribute of an event start tag, when it is a plain word.
fn level_of(start_tag: &str) -> Option<String> {
    let (_, after) = start_tag.split_once(" level=\"")?;
    let (level, _) = after.split_once('"')?;
    let is_word = !level.is_empty()
        && level.len() <= MAX_LEVEL_LENGTH
        && level.chars().all(|letter| letter.is_ascii_alphabetic());
    is_word.then(|| level.to_ascii_uppercase())
}

/// Replaces the five predefined XML entities.
fn unescape(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

#[cfg(test)]
#[path = "game_output_tests.rs"]
mod tests;
