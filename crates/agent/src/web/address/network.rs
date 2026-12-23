use std::error::Error;
use std::fmt::{self, Display, Formatter};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

use reqwest::dns::{Addrs, Name, Resolve, Resolving};
use tokio::net::lookup_host;

const NEARBY: [&str; 8] = [
    "localhost",
    "local",
    "lan",
    "home",
    "internal",
    "intranet",
    "home.arpa",
    "test",
];

#[derive(Debug)]
pub(in crate::web) struct LeadsInside;

impl Display for LeadsInside {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str("the address leads into a private network")
    }
}

impl Error for LeadsInside {}

pub(in crate::web) struct Guard(pub(in crate::web) String);

impl Resolve for Guard {
    fn resolve(&self, name: Name) -> Resolving {
        let is_the_site = name.as_str().eq_ignore_ascii_case(&self.0);
        Box::pin(async move {
            let found = lookup_host((name.as_str(), 0)).await?;
            let mut found = found.collect();
            if is_the_site {
                found = safe(name.as_str(), found)?;
            }
            Ok(Box::new(found.into_iter()) as Addrs)
        })
    }
}

fn safe(name: &str, mut found: Vec<SocketAddr>) -> Result<Vec<SocketAddr>, LeadsInside> {
    if !is_nearby(name) {
        let before = found.len();
        found.retain(|address| is_public(address.ip()));
        if found.is_empty() && before > 0 {
            return Err(LeadsInside);
        }
    }
    Ok(found)
}

pub(super) fn is_nearby(host: &str) -> bool {
    let host = host.trim_matches(['[', ']']).trim_end_matches('.');
    if let Ok(ip) = host.parse::<IpAddr>() {
        return !is_public(ip);
    }
    let host = host.to_lowercase();
    let belongs = |name: &str| host == name || host.ends_with(&format!(".{name}"));
    !host.contains('.') || NEARBY.iter().any(|name| belongs(name))
}

fn is_public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => is_public_v4(ip),
        IpAddr::V6(ip) => is_public_v6(ip),
    }
}

fn is_public_v4(ip: Ipv4Addr) -> bool {
    let special = match ip.octets() {
        [0 | 127, ..] | [192, 0, 0, _] | [198, 18 | 19, ..] | [240..=255, ..] => true,
        [100, second, ..] => (64..128).contains(&second),
        _ => false,
    };
    !(special
        || ip.is_private()
        || ip.is_link_local()
        || ip.is_documentation()
        || ip.is_multicast())
}

fn is_public_v6(ip: Ipv6Addr) -> bool {
    let parts = ip.segments();
    let inner = |high: u16, low: u16| {
        let [[a, b], [c, d]] = [high.to_be_bytes(), low.to_be_bytes()];
        is_public_v4(Ipv4Addr::new(a, b, c, d))
    };
    match parts {
        [0, 0, 0, 0, 0, 0 | 0xffff, high, low] | [0x64, 0xff9b, 0, 0, 0, 0, high, low] => {
            inner(high, low)
        }
        [0x2002, high, low, ..] => inner(high, low),
        [0x2001, 0xdb8, ..] => false,
        [first, ..] => (0x2000..0x4000).contains(&first),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_near_is_known_by_its_name_or_number() {
        for host in [
            "localhost",
            "app.localhost",
            "studio",
            "nas.local",
            "Printer.LAN.",
            "127.0.0.1",
            "192.168.1.140",
            "169.254.169.254",
            "100.64.0.1",
            "[::1]",
            "[fd00::1]",
            "[fe80::1]",
            "[::ffff:10.0.0.1]",
            "[64:ff9b::a00:1]",
        ] {
            assert!(is_nearby(host), "{host}");
        }
        for host in [
            "example.com",
            "local.example.com",
            "8.8.8.8",
            "100.128.0.1",
            "[2606:4700::1111]",
            "[::ffff:8.8.8.8]",
        ] {
            assert!(!is_nearby(host), "{host}");
        }
    }

    #[test]
    fn a_public_name_can_not_lead_inside() {
        let at = |ip: &str| SocketAddr::new(ip.parse().unwrap(), 0);
        assert!(safe("example.com", vec![at("127.0.0.1"), at("10.1.1.1")]).is_err());
        let mixed = safe("example.com", vec![at("10.1.1.1"), at("8.8.8.8")]);
        assert_eq!(mixed.unwrap(), [at("8.8.8.8")]);
        let near = safe("nas.local", vec![at("192.168.1.9")]);
        assert_eq!(near.unwrap(), [at("192.168.1.9")]);
        assert!(safe("gone.example.com", Vec::new()).unwrap().is_empty());
    }
}
