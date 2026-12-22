//! Behind a reverse proxy over loopback (E16 M3 T4b): clients behind a trusted proxy count as
//! their own addresses, an IPv6 client by its /64; a forwarded header from an untrusted peer is
//! ignored.

use super::*;
use crate::config::TrustedProxy;

/// A configuration that trusts `proxies` and takes one connection per address.
fn behind(proxies: &[&str]) -> Config {
    let mut config = config(Limits {
        connections_per_address: 1,
        ..fast()
    });
    config.server.trusted_proxies = (proxies.iter())
        .map(|proxy| TrustedProxy::try_from(String::from(*proxy)).unwrap())
        .collect();
    config
}

/// A client connected for `client` as a proxy connects (its `X-Forwarded-For`), greeted; `None`
/// if the server closed the connection instead.
async fn through(running: &Running, client: Option<&str>) -> Option<Client> {
    let mut connected = Client::connect_forwarded(running.address, client)
        .await
        .ok()?;
    match connected.hello("test").await {
        Ok(Some(ServerMessage::Welcome { .. })) => Some(connected),
        _ => None,
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn clients_behind_a_trusted_proxy_count_as_their_own_addresses() {
    let running = start(&behind(&["127.0.0.1"])).await.unwrap();
    let first = through(&running, Some("203.0.113.1")).await;
    assert!(first.is_some(), "a place per client");
    let second = through(&running, Some("203.0.113.2")).await;
    assert!(second.is_some(), "another client, another place");
    let again = through(&running, Some("198.51.100.7, 203.0.113.1")).await;
    assert!(
        again.is_none(),
        "the last entry is the client, whose place is taken"
    );
    // An IPv6 client counts by its /64.
    let six = through(&running, Some("2001:db8::1")).await;
    assert!(six.is_some());
    assert!(
        through(&running, Some("2001:db8::2")).await.is_none(),
        "the same /64"
    );
    let other = through(&running, Some("2001:db8:0:1::1")).await;
    assert!(other.is_some(), "another /64");
    // Without a header that reads, the proxy's own address counts.
    let proxy = through(&running, None).await;
    assert!(proxy.is_some());
    assert!(through(&running, Some("unknown")).await.is_none());
    // A client's place is free again once its connection closed.
    first.unwrap().close().await;
    let mut attempts = 0;
    while through(&running, Some("203.0.113.1")).await.is_none() {
        attempts += 1;
        assert!(attempts < 100, "the place is never freed");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    for client in [second, six, other, proxy].into_iter().flatten() {
        client.close().await;
    }
    running.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_forwarded_header_from_an_untrusted_peer_is_ignored() {
    let running = start(&behind(&[])).await.unwrap();
    let first = through(&running, Some("203.0.113.1")).await;
    assert!(first.is_some());
    let second = through(&running, Some("203.0.113.2")).await;
    assert!(second.is_none(), "both count as the peer's own address");
    first.unwrap().close().await;
    running.shutdown().await;
}

/// A proxy whose address comes from its network (a container's; E22 M3) is trusted by the network,
/// and only by the one it is in.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_proxy_in_a_trusted_network_names_its_clients() {
    let running = start(&behind(&["172.18.0.0/16", "127.0.0.0/8"]))
        .await
        .unwrap();
    let first = through(&running, Some("203.0.113.1")).await;
    let second = through(&running, Some("203.0.113.2")).await;
    assert!(first.is_some() && second.is_some(), "a place per client");
    for client in [first, second].into_iter().flatten() {
        client.close().await;
    }
    running.shutdown().await;

    let running = start(&behind(&["172.18.0.0/16", "fd00::/8"]))
        .await
        .unwrap();
    let first = through(&running, Some("203.0.113.1")).await;
    assert!(first.is_some());
    let second = through(&running, Some("203.0.113.2")).await;
    assert!(second.is_none(), "loopback is in neither network");
    first.unwrap().close().await;
    running.shutdown().await;
}

/// The configuration names a proxy it refuses, and why.
#[test]
fn the_configuration_reads_addresses_and_networks() {
    let read = |proxies: &str| {
        let text = format!(
            "[server]\ntrusted_proxies = {proxies}\n[content]\npacks = \"packs\"\n\
             [[offer]]\nid = \"one\"\nscenario = \"one.toml\"\n"
        );
        Config::parse(&text, &root())
    };
    let config = read(r#"["127.0.0.1", "172.18.0.0/16", "fd00::/8"]"#).unwrap();
    assert_eq!(config.server.trusted_proxies.len(), 3);
    let everyone = read(r#"["0.0.0.0/0"]"#).unwrap_err().to_string();
    assert!(
        everyone.contains("trusted_proxies: 0.0.0.0/0: not a private network"),
        "{everyone}"
    );
}
