use std::io;
use std::time::Duration;

use reqwest::Url;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::select;
use tokio::sync::mpsc;
use tokio::time::timeout;

const HERE: &str = "http://127.0.0.1";
const LONGEST_REQUEST: usize = 16 * 1024;
const PATIENCE: Duration = Duration::from_secs(10);
const WELL: &str = "Done. You can close this page and go back to ferris-code.";
const BADLY: &str = "You weren't signed in. You can close this page and go back to ferris-code.";
const NOT_HERE: &str = "There is nothing here.";
const REFUSED: &str = "The site didn't let you in.";

pub struct Doorway {
    listener: TcpListener,
    path: &'static str,
    address: String,
}

#[derive(Debug)]
pub struct Visit {
    pub code: Result<String, String>,
    pub issuer: Option<String>,
    pub client: Option<String>,
}

impl Doorway {
    pub async fn open(path: &'static str) -> io::Result<Self> {
        let listener = TcpListener::bind(("127.0.0.1", 0)).await?;
        let port = listener.local_addr()?.port();
        Ok(Self {
            listener,
            path,
            address: format!("{HERE}:{port}{path}"),
        })
    }

    pub fn address(&self) -> &str {
        &self.address
    }

    pub async fn wait(&self, state: &str) -> Visit {
        let (tell, mut visits) = mpsc::channel(1);
        loop {
            select! {
                Some(visit) = visits.recv() => return visit,
                Ok((stream, _)) = self.listener.accept() => {
                    let (tell, state, path) = (tell.clone(), state.to_owned(), self.path);
                    tokio::spawn(async move {
                        let visit = timeout(PATIENCE, meet(stream, path, &state)).await;
                        if let Ok(Ok(Some(visit))) = visit {
                            let _ = tell.send(visit).await;
                        }
                    });
                }
            }
        }
    }
}

async fn meet(mut stream: TcpStream, path: &str, state: &str) -> io::Result<Option<Visit>> {
    let mut asked = Vec::new();
    while !asked.windows(4).any(|end| end == b"\r\n\r\n") {
        let read = stream.read_buf(&mut asked).await?;
        if read == 0 || asked.len() > LONGEST_REQUEST {
            return Ok(None);
        }
    }
    let visit = visit(&String::from_utf8_lossy(&asked), path, state);
    let (status, words) = match &visit {
        Some(Visit { code: Ok(_), .. }) => ("200 OK", WELL),
        Some(_) => ("200 OK", BADLY),
        None => ("404 Not Found", NOT_HERE),
    };
    stream.write_all(page(status, words).as_bytes()).await?;
    stream.shutdown().await?;
    Ok(visit)
}

fn visit(asked: &str, path: &str, state: &str) -> Option<Visit> {
    let mut words = asked.lines().next()?.split(' ');
    let place = (words.next()? == "GET").then(|| words.next()).flatten()?;
    let place = Url::parse(HERE).ok()?.join(place).ok()?;
    let given = |name: &str| {
        let mut pairs = place.query_pairs();
        let value = pairs.find(|(known, _)| known == name)?.1.into_owned();
        (!value.is_empty()).then_some(value)
    };
    if place.path() != path || given("state").as_deref() != Some(state) {
        return None;
    }
    let code = match (given("error"), given("code")) {
        (None, Some(code)) => Ok(code),
        (Some(error), _) if error == "access_denied" => Err(REFUSED.to_owned()),
        (Some(error), _) => {
            let why = given("error_description").unwrap_or(error);
            let why = why.chars().filter(|c| !c.is_control()).take(200);
            Err(format!("The site answered: {}", why.collect::<String>()))
        }
        (None, None) => Err(REFUSED.to_owned()),
    };
    Some(Visit {
        code,
        issuer: given("iss"),
        client: given("client_id"),
    })
}

fn page(status: &str, words: &str) -> String {
    let body = format!(
        "<!doctype html><html lang=\"en\"><meta charset=\"utf-8\"><title>ferris-code</title>\
         <style>:root{{color-scheme:light dark}}body{{display:grid;place-items:center;height:90vh;\
         font:18px system-ui,sans-serif}}</style><p>{words}</p></html>"
    );
    format!(
        "HTTP/1.1 {status}\r\ncontent-type: text/html; charset=utf-8\r\ncontent-length: {}\r\n\
         cache-control: no-store\r\nreferrer-policy: no-referrer\r\n\
         content-security-policy: default-src 'none'; style-src 'unsafe-inline'\r\n\
         connection: close\r\n\r\n{body}",
        body.len()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_answer_that_was_asked_for_is_let_in() {
        let ask = |line: &str| {
            let asked = format!("{line} HTTP/1.1\r\nhost: x\r\n\r\n");
            visit(&asked, "/callback", "s1")
        };
        let good = ask("GET /callback?code=a%2Fb&state=s1&iss=https%3A%2F%2Fa.b&client_id=c1");
        let good = good.unwrap();
        assert_eq!(good.code.as_deref(), Ok("a/b"));
        assert_eq!(good.issuer.as_deref(), Some("https://a.b"));
        assert_eq!(good.client.as_deref(), Some("c1"));
        for wrong in [
            "GET /callback?code=a&state=other",
            "GET /callback?code=a",
            "GET /favicon.ico",
            "GET /other?code=a&state=s1",
            "POST /callback?code=a&state=s1",
            "",
        ] {
            assert!(ask(wrong).is_none(), "{wrong}");
        }
        let no = ask("GET /callback?error=access_denied&state=s1").unwrap();
        assert_eq!(no.code.unwrap_err(), REFUSED);
        let why = ask("GET /callback?error=x&error_description=Too+late%0a&state=s1").unwrap();
        assert_eq!(why.code.unwrap_err(), "The site answered: Too late");
    }
}
