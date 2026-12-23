use crate::provider::Failure;

const LONGEST_LINE: usize = 4 * 1024 * 1024;

#[derive(Default)]
pub(in crate::provider) struct Events {
    unread: Vec<u8>,
}

impl Events {
    pub(in crate::provider) fn read(&mut self, bytes: &[u8]) -> Result<Vec<Vec<u8>>, Failure> {
        self.unread.extend_from_slice(bytes);
        let mut events = Vec::new();
        let mut start = 0;
        while let Some(length) = self.unread[start..].iter().position(|b| *b == b'\n') {
            let line = &self.unread[start..start + length];
            if let Some(data) = line.strip_prefix(b"data:") {
                events.push(data.trim_ascii().to_vec());
            }
            start += length + 1;
        }
        self.unread.drain(..start);
        if self.unread.len() > LONGEST_LINE {
            return Err(Failure::Cut);
        }
        Ok(events)
    }
}
