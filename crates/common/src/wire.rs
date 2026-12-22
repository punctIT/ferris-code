use std::io::{self, BufRead, BufReader, ErrorKind, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

pub const PROTOCOL: u32 = 1;

const NAME: &str = "rust-code";
const PORT: u16 = 47_862;
const PORT_VARIABLE: &str = "RUST_CODE_PORT";
const LONGEST_LINE: u64 = 32 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Greeting {
    name: String,
    pub protocol: u32,
}

pub fn address() -> SocketAddr {
    let port = std::env::var(PORT_VARIABLE)
        .ok()
        .and_then(|port| port.parse().ok())
        .unwrap_or(PORT);
    SocketAddr::from((Ipv4Addr::LOCALHOST, port))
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

pub fn greet(mut stream: &TcpStream, lines: &mut Lines<TcpStream>) -> io::Result<Greeting> {
    let ours = Greeting {
        name: NAME.into(),
        protocol: PROTOCOL,
    };
    write(&mut stream, &ours)?;
    let theirs: Greeting = lines.read()?;
    if theirs.name != NAME {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "this is not rust-code",
        ));
    }
    Ok(theirs)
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
    fn a_web_page_is_not_a_greeting() {
        let mut lines = Lines::new(&b"POST / HTTP/1.1\r\n\r\n{}\n"[..]);
        assert!(lines.read::<Greeting>().is_err());
    }
}
