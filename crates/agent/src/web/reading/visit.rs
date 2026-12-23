use std::error::Error;
use std::time::Duration;

use reqwest::header::{ACCEPT, CONTENT_TYPE, LOCATION};
use reqwest::redirect::Policy;
use reqwest::{Client, Response, StatusCode};
use tokio::task::spawn_blocking;

use crate::web::address::network::{Guard, LeadsInside};
use crate::web::{Address, Page};

const CONNECT: Duration = Duration::from_secs(10);
const PATIENCE: Duration = Duration::from_secs(30);
const MOST_BYTES: usize = 4 * 1024 * 1024;
const MOST_MOVES: usize = 5;
const WANTED: &str = "text/markdown, text/html;q=0.9, text/plain;q=0.8, */*;q=0.1";

fn client(address: &Address) -> Result<Client, String> {
    let client = Client::builder()
        .user_agent(concat!("ferris-code/", env!("CARGO_PKG_VERSION")))
        .connect_timeout(CONNECT)
        .timeout(PATIENCE)
        .redirect(Policy::none())
        .dns_resolver(Guard(address.host().to_owned()));
    let client = client.build();
    client.map_err(|_| "Web pages can't be opened here.".into())
}

#[derive(Debug)]
pub enum Answer {
    Page(Page),
    Moved(Address),
}

pub async fn visit(
    asked: &Address,
    is_allowed: impl Fn(&Address) -> bool,
) -> Result<Answer, String> {
    let mut address = asked.clone();
    for _ in 0..=MOST_MOVES {
        let request = client(&address)?
            .get(address.url().clone())
            .header(ACCEPT, WANTED);
        let response = request.send().await.map_err(|err| trouble(&err))?;
        let Some(place) = moved(&response) else {
            return read(response, address).await.map(Answer::Page);
        };
        let next = address.next(&place);
        let next = next.ok_or("The page sends me to something that is not a web page.")?;
        if !address.leads_on_to(&next, &is_allowed) {
            return Ok(Answer::Moved(next));
        }
        address = next;
    }
    Err("The site keeps sending me from one address to another.".into())
}

fn moved(response: &Response) -> Option<String> {
    let sends_on = matches!(response.status().as_u16(), 301 | 302 | 303 | 307 | 308);
    let place = response.headers().get(LOCATION).filter(|_| sends_on)?;
    Some(String::from_utf8_lossy(place.as_bytes()).into_owned())
}

async fn read(mut response: Response, address: Address) -> Result<Page, String> {
    if !response.status().is_success() {
        return Err(refusal(response.status()));
    }
    let kind = response.headers().get(CONTENT_TYPE);
    let kind = kind.and_then(|kind| kind.to_str().ok()).unwrap_or_default();
    let kind = kind.to_owned();
    Page::check(&kind)?;
    let mut bytes = Vec::new();
    while let Some(more) = response.chunk().await.map_err(|err| trouble(&err))? {
        bytes.extend_from_slice(&more);
        if bytes.len() > MOST_BYTES {
            break;
        }
    }
    let cut = bytes.len() > MOST_BYTES;
    bytes.truncate(MOST_BYTES);
    let page = spawn_blocking(move || Page::new(address, &kind, &bytes, cut));
    let page = page.await;
    page.unwrap_or_else(|_| Err("This page can't be read.".into()))
}

fn refusal(status: StatusCode) -> String {
    let number = status.as_u16();
    match number {
        404 | 410 => format!("This page doesn't exist ({number})."),
        401 | 403 | 407 | 451 => format!("The site doesn't show this page to me ({number})."),
        429 => format!("The site wants fewer visits for now ({number})."),
        500..=599 => format!("The site has problems right now ({number})."),
        _ => format!("The site gave an unexpected answer ({number})."),
    }
}

fn trouble(err: &reqwest::Error) -> String {
    let mut cause = err.source();
    while let Some(why) = cause {
        if why.is::<LeadsInside>() {
            return "This address leads into a private network, so it wasn't opened.".into();
        }
        cause = why.source();
    }
    if err.is_timeout() {
        "The site didn't answer in time.".into()
    } else {
        "The site can't be reached.".into()
    }
}
