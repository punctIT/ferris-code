use std::io::{self, BufRead, BufReader, ErrorKind, Read, Write};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::connection::pipe::{Stream, TryClone};

const PROTOCOL: u32 = 20;

const LONGEST_LINE: u64 = 32 * 1024 * 1024;

#[derive(Serialize, Deserialize)]
struct Greeting {
    protocol: u32,
}

pub fn write<T: Serialize>(out: &mut impl Write, message: &T) -> io::Result<()> {
    let mut line = serde_json::to_vec(message)?;
    line.push(b'\n');
    out.write_all(&line)
}

pub struct Lines<R>(BufReader<R>);

impl<R: Read> Lines<R> {
    pub fn new(from: R) -> Self {
        Self(BufReader::new(from))
    }

    pub fn read<T: DeserializeOwned>(&mut self) -> io::Result<T> {
        let mut line = Vec::new();
        (&mut self.0)
            .take(LONGEST_LINE)
            .read_until(b'\n', &mut line)?;
        if line.last() != Some(&b'\n') {
            return Err(ErrorKind::UnexpectedEof.into());
        }
        Ok(serde_json::from_slice(&line)?)
    }
}

pub fn open(mut stream: &Stream) -> io::Result<Lines<Stream>> {
    write(&mut stream, &Greeting { protocol: PROTOCOL })?;
    let mut lines = Lines::new(stream.try_clone()?);
    let theirs: Greeting = lines.read()?;
    if theirs.protocol != PROTOCOL {
        return Err(ErrorKind::Unsupported.into());
    }
    Ok(lines)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ClientRequest, SessionId};

    #[test]
    fn messages_survive_the_trip() {
        let sent = [
            ClientRequest::OpenSession(SessionId(7)),
            ClientRequest::ReadFolder("C:\\work\nnew line “ț”".into()),
        ];
        let mut bytes = Vec::new();
        for message in &sent {
            write(&mut bytes, message).unwrap();
        }
        assert_eq!(bytes.iter().filter(|b| **b == b'\n').count(), 2);
        let mut lines = Lines::new(bytes.as_slice());
        for message in &sent {
            assert_eq!(lines.read::<ClientRequest>().unwrap(), *message);
        }
        let end = lines.read::<ClientRequest>().unwrap_err();
        assert_eq!(end.kind(), ErrorKind::UnexpectedEof);
    }

    #[test]
    fn half_a_line_is_not_a_message() {
        let mut lines = Lines::new(&b"{\"Interrupt\":3}"[..]);
        assert!(lines.read::<ClientRequest>().is_err());
    }

    #[test]
    fn something_else_is_not_a_greeting() {
        let mut lines = Lines::new(&b"hello?\n{}\n"[..]);
        assert!(lines.read::<Greeting>().is_err());
    }
}
