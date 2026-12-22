const LONGEST: usize = 16 * 1024 * 1024;

#[derive(Default)]
pub struct Events {
    unread: Vec<u8>,
    data: Vec<u8>,
}

pub struct TooLong;

impl Events {
    pub fn read(&mut self, bytes: &[u8]) -> Result<Vec<Vec<u8>>, TooLong> {
        self.unread.extend_from_slice(bytes);
        let mut events = Vec::new();
        let mut start = 0;
        while let Some(length) = self.unread[start..].iter().position(|b| *b == b'\n') {
            let line = self.unread[start..start + length].trim_ascii_end();
            if line.is_empty() {
                if let Some(event) = take(&mut self.data) {
                    events.push(event);
                }
            } else if let Some(data) = line.strip_prefix(b"data:") {
                self.data.extend_from_slice(data.trim_ascii_start());
                self.data.push(b'\n');
            }
            start += length + 1;
        }
        self.unread.drain(..start);
        if self.unread.len() + self.data.len() > LONGEST {
            return Err(TooLong);
        }
        Ok(events)
    }

    pub fn last(mut self) -> Option<Vec<u8>> {
        take(&mut self.data)
    }
}

fn take(data: &mut Vec<u8>) -> Option<Vec<u8>> {
    (!data.is_empty()).then(|| std::mem::take(data))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_event_can_come_in_pieces_and_on_many_lines() {
        let mut events = Events::default();
        let mut read = |text: &str| {
            let found = events.read(text.as_bytes()).ok().unwrap();
            let texts = found.into_iter().map(|e| String::from_utf8(e).unwrap());
            texts.collect::<Vec<_>>()
        };
        assert!(read(": hello\nevent: message\nda").is_empty());
        assert!(read("ta: {\"a\":\r\ndata: 1}\r\n").is_empty());
        let rest = read("\r\nid: 4\ndata:\n\ndata: 2\n\n");
        assert_eq!(rest, ["{\"a\":\n1}\n", "\n", "2\n"]);
        assert!(read("data: 3\n").is_empty());
        assert_eq!(events.last().unwrap(), b"3\n");
    }
}
