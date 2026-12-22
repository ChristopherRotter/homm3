//! The addresses players dial (`[server] public_url` and `addresses`; E22 M1 T6). The welcome names
//! the server by one of them, and a client goes on only if that is, letter by letter, the address
//! it was given (`h3_view::remote`'s and [`crate::client`]'s check; ADR-0021 point 1): neither side
//! changes a spelling. So an address no client can dial stops the start, with the spelling that
//! would do ([`check`]); one that can be dialed but is not spelled as people write it works for
//! those who type it exactly so, and the operator is told ([`usual`]).

use h3_protocol::card;
use tokio_tungstenite::tungstenite::http::Uri;

/// Checks that a client can dial `url`; why not otherwise, with the right spelling if there is one.
pub(crate) fn check(url: &str) -> Result<(), String> {
    if !card::is_address(url) {
        let meant = meant(url).map_or_else(String::new, |meant| format!(": write {meant:?}"));
        return Err(format!("not a ws:// or wss:// address{meant}"));
    }
    let (Ok(uri), Some((_, port))) = (url.parse::<Uri>(), host_port(url)) else {
        return Err(String::from("no address a client can dial"));
    };
    let host = uri.host().unwrap_or_default();
    if host.is_empty() {
        return Err(String::from("it names no host"));
    }
    if !(port.is_none_or(|port| port.parse::<u16>().is_ok_and(|port| port > 0))) {
        return Err(String::from("its port is not a number from 1 to 65535"));
    }
    let unspecified = ["0.0.0.0", "[::]"].contains(&host);
    if unspecified {
        return Err(String::from(
            "this is where the server listens, not an address players can dial: write this \
             machine's own on the network, like \"ws://192.168.1.5:7878\"",
        ));
    }
    Ok(())
}

/// The spelling people use for the address `url`, which [`check`] took, if it is another: the host
/// in small letters, no port the scheme has anyway, no lone `/` at the end.
pub(crate) fn usual(url: &str) -> Option<String> {
    let uri = url.parse::<Uri>().ok()?;
    let scheme = uri.scheme_str()?;
    let host = uri.host()?.to_ascii_lowercase();
    let own = if scheme == "wss" { 443 } else { 80 };
    let port = (uri.port_u16().filter(|port| *port != own))
        .map_or_else(String::new, |port| format!(":{port}"));
    let path = (uri.path_and_query().map(|path| path.as_str()))
        .filter(|path| *path != "/")
        .unwrap_or_default();
    let usual = format!("{scheme}://{host}{port}{path}");
    (usual != url).then_some(usual)
}

/// The host and the port, if it names one, of an address `url` without encryption (`ws://`), which
/// [`check`] took.
pub(crate) fn plain(url: &str) -> Option<(&str, Option<&str>)> {
    host_port(url).filter(|_| url.starts_with("ws://"))
}

/// Whether the host `host` of an address is the machine of whoever dials it.
pub(crate) fn is_this_machine(host: &str) -> bool {
    let ip = host.trim_start_matches('[').trim_end_matches(']').parse();
    host.eq_ignore_ascii_case("localhost") || ip.is_ok_and(|ip: std::net::IpAddr| ip.is_loopback())
}

/// The host of `url` and its port as they are written, if it has a scheme.
fn host_port(url: &str) -> Option<(&str, Option<&str>)> {
    let (_, rest) = url.split_once("://")?;
    let authority = rest.split(['/', '?', '#']).next()?;
    let place = authority.rsplit_once('@').map_or(authority, |(_, at)| at);
    // An IPv6 address holds colons in its brackets.
    let after = place.rfind(']').map_or(0, |end| end + 1);
    Some(match place[after..].split_once(':') {
        Some((host, port)) => (&place[..after + host.len()], Some(port)),
        None => (place, None),
    })
}

/// The WebSocket address that `url`, which is none, may have been meant as: a web page's address, a
/// scheme in capitals, a name or an IP address without a scheme.
fn meant(url: &str) -> Option<String> {
    let (scheme, rest) = url.split_once("://").unwrap_or(("", url));
    let scheme = match scheme.to_ascii_lowercase().as_str() {
        "https" | "wss" => "wss",
        "http" | "ws" => "ws",
        // At home there is no certificate.
        "" if rest.starts_with(|c: char| c.is_ascii_digit()) => "ws",
        "" => "wss",
        _ => return None,
    };
    let meant = format!("{scheme}://{rest}");
    // [`check`] asks here only about what is no address, so it does not come back.
    (card::is_address(&meant) && check(&meant).is_ok()).then(|| usual(&meant).unwrap_or(meant))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_a_client_can_dial_is_taken() {
        for url in [
            "wss://h3.example.org",
            "wss://h3.example.org:7878",
            "wss://h3.example.org/arena",
            "ws://192.168.1.5:7878",
            "ws://[fd00::5]:7878",
            "ws://localhost",
        ] {
            assert_eq!((check(url), usual(url)), (Ok(()), None), "{url}");
        }
    }

    #[test]
    fn an_address_no_client_can_dial_is_refused_with_the_right_spelling() {
        for (url, right) in [
            ("https://h3.example.org/", "write \"wss://h3.example.org\""),
            ("http://10.0.0.2:7878", "write \"ws://10.0.0.2:7878\""),
            ("h3.example.org", "write \"wss://h3.example.org\""),
            ("192.168.1.5:7878", "write \"ws://192.168.1.5:7878\""),
            ("WSS://H3.example.org", "write \"wss://h3.example.org\""),
            ("ws://0.0.0.0:7878", "like \"ws://192.168.1.5:7878\""),
            ("ws://[::]:7878", "like \"ws://192.168.1.5:7878\""),
            ("wss://h3.example.org:99999", "from 1 to 65535"),
            ("wss://h3.example.org:0", "from 1 to 65535"),
            ("wss://h3.example.org:", "from 1 to 65535"),
            ("wss://h3.example.org:arena", "from 1 to 65535"),
            ("wss://:7878", "no host"),
            ("wss:///arena", "no address a client can dial"),
            ("ftp://h3.example.org", "not a ws:// or wss:// address"),
            ("wss://h3 example.org", "not a ws:// or wss:// address"),
            ("", "not a ws:// or wss:// address"),
        ] {
            let why = check(url).unwrap_err();
            assert!(why.contains(right), "{url}: {why}");
        }
    }

    #[test]
    fn an_unusual_spelling_has_a_usual_one() {
        for (url, right) in [
            ("wss://h3.example.org/", "wss://h3.example.org"),
            ("wss://H3.Example.org", "wss://h3.example.org"),
            ("wss://h3.example.org:443", "wss://h3.example.org"),
            ("ws://h3.example.org:80/", "ws://h3.example.org"),
            (
                "wss://H3.example.org:80/Arena",
                "wss://h3.example.org:80/Arena",
            ),
            ("wss://ann@h3.example.org#top", "wss://h3.example.org"),
        ] {
            assert_eq!(check(url), Ok(()), "{url}");
            assert_eq!(usual(url).as_deref(), Some(right), "{url}");
        }
    }
}
