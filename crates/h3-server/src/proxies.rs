//! The reverse proxies the server trusts (`[server] trusted_proxies`; E16 M3 T4b, networks since
//! E22 M3): single addresses, and private networks in CIDR notation, since a proxy in a container
//! beside the server gets its address from its network.
//!
//! Whoever connects from a trusted address names the client itself, and with it escapes every
//! limit per address. So a network is accepted only if it lies in a private range, which nobody
//! reaches over the internet; a public proxy is listed by its address (*provisional*: E22's review
//! list).

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use serde::Deserialize;

/// The ranges a network of proxies must lie in, each with its prefix length: private (RFC 1918),
/// shared by a carrier or an overlay (RFC 6598), loopback and link-local; for IPv6 loopback,
/// unique local (RFC 4193) and link-local.
const PRIVATE: [(IpAddr, u8); 9] = [
    (IpAddr::V4(Ipv4Addr::new(10, 0, 0, 0)), 8),
    (IpAddr::V4(Ipv4Addr::new(172, 16, 0, 0)), 12),
    (IpAddr::V4(Ipv4Addr::new(192, 168, 0, 0)), 16),
    (IpAddr::V4(Ipv4Addr::new(100, 64, 0, 0)), 10),
    (IpAddr::V4(Ipv4Addr::new(127, 0, 0, 0)), 8),
    (IpAddr::V4(Ipv4Addr::new(169, 254, 0, 0)), 16),
    (IpAddr::V6(Ipv6Addr::LOCALHOST), 128),
    (IpAddr::V6(Ipv6Addr::new(0xfc00, 0, 0, 0, 0, 0, 0, 0)), 7),
    (IpAddr::V6(Ipv6Addr::new(0xfe80, 0, 0, 0, 0, 0, 0, 0)), 10),
];

/// One entry of `trusted_proxies`: an address, or a network of them (`172.18.0.0/16`,
/// `fd00::/8`). An IPv4 address mapped into IPv6 is its IPv4 address, in an entry as in a peer's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(try_from = "String")]
pub struct TrustedProxy {
    /// The address, or the network's first; canonical ([`IpAddr::to_canonical`]).
    address: IpAddr,
    /// How many leading bits of a peer's address must be the same: all of them for an address.
    prefix: u8,
}

/// An address as a number, with the bits it has.
fn bits(address: IpAddr) -> (u128, u8) {
    match address {
        IpAddr::V4(v4) => (u128::from(u32::from(v4)), 32),
        IpAddr::V6(v6) => (u128::from(v6), 128),
    }
}

/// Whether the canonical `address` lies in the network of `prefix` bits that starts at `network`:
/// an address of the other family never does.
fn within(network: IpAddr, prefix: u8, address: IpAddr) -> bool {
    let ((network, width), (address, other)) = (bits(network), bits(address));
    let host = u32::from(width.saturating_sub(prefix));
    // A shift by all 128 bits (an IPv6 `/0`) leaves nothing to compare.
    let leading = |bits: u128| bits.checked_shr(host).unwrap_or(0);
    width == other && leading(network) == leading(address)
}

impl TrustedProxy {
    /// Whether a connection from `peer` comes from this proxy.
    pub fn contains(&self, peer: IpAddr) -> bool {
        within(self.address, self.prefix, peer.to_canonical())
    }

    /// Whether it is on this machine, as the shipped configuration's.
    pub(crate) fn is_this_machine(&self) -> bool {
        self.address.is_loopback()
    }
}

impl From<IpAddr> for TrustedProxy {
    fn from(address: IpAddr) -> Self {
        let address = address.to_canonical();
        let prefix = bits(address).1;
        Self { address, prefix }
    }
}

impl TryFrom<String> for TrustedProxy {
    type Error = String;

    fn try_from(text: String) -> Result<Self, String> {
        let refused = |why: &str| format!("trusted_proxies: {text}: {why}");
        let address = |text: &str| {
            text.parse::<IpAddr>()
                .map_err(|_| refused("neither an address nor a network (172.18.0.0/16)"))
        };
        let Some((first, prefix)) = text.split_once('/') else {
            return address(&text).map(Self::from);
        };
        let first = address(first)?;
        let digits = !prefix.is_empty() && prefix.bytes().all(|b| b.is_ascii_digit());
        let prefix = (prefix.parse::<u8>().ok())
            .filter(|prefix| digits && *prefix <= bits(first).1)
            .ok_or_else(|| refused("the network's length is 0 to 32, for IPv6 0 to 128"))?;
        // A network of IPv4 addresses mapped into IPv6 (`::ffff:172.18.0.0/112`) is the IPv4 one.
        let (network, prefix) = match (first, first.to_canonical(), prefix.checked_sub(96)) {
            (IpAddr::V6(_), v4 @ IpAddr::V4(_), Some(prefix)) => (v4, prefix),
            _ => (first, prefix),
        };
        let private = (PRIVATE.iter())
            .any(|(range, length)| prefix >= *length && within(*range, *length, network));
        if !private {
            return Err(refused(
                "not a private network: whoever connects from it would name its own address and \
                 escape the limits; list a public proxy by its address",
            ));
        }
        // A bit beyond the length is a slip: of the length, or of the address.
        let (number, width) = bits(network);
        let host = u32::from(width.saturating_sub(prefix));
        if number.trailing_zeros() < host {
            return Err(refused(
                "not a network's first address: write the network (172.18.0.0/16) or, without a \
                 length, the address alone",
            ));
        }
        Ok(Self {
            address: network,
            prefix,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn proxy(text: &str) -> TrustedProxy {
        TrustedProxy::try_from(String::from(text)).unwrap()
    }

    fn trusts(text: &str, peer: &str) -> bool {
        proxy(text).contains(peer.parse().unwrap())
    }

    fn refusal(text: &str) -> String {
        TrustedProxy::try_from(String::from(text)).unwrap_err()
    }

    #[test]
    fn an_address_is_itself_alone() {
        assert!(trusts("172.18.0.2", "172.18.0.2"));
        assert!(!trusts("172.18.0.2", "172.18.0.3"));
        assert!(trusts("203.0.113.7", "203.0.113.7"), "a public one too");
        assert!(trusts("::1", "::1") && !trusts("::1", "::2"));
        assert!(!trusts("::1", "127.0.0.1"));
        // Mapped into IPv6, on either side.
        assert!(trusts("127.0.0.1", "::ffff:127.0.0.1"));
        assert!(trusts("::ffff:127.0.0.1", "127.0.0.1"));
        assert_eq!(proxy("::ffff:10.0.0.1"), proxy("10.0.0.1"));
        assert_eq!(proxy("10.0.0.1/32"), proxy("10.0.0.1"));
        assert_eq!(proxy("fd00::1/128"), proxy("fd00::1"));
    }

    #[test]
    fn a_network_is_its_addresses() {
        assert!(trusts("172.18.0.0/16", "172.18.0.0"));
        assert!(trusts("172.18.0.0/16", "172.18.255.255"));
        assert!(!trusts("172.18.0.0/16", "172.19.0.0"));
        assert!(!trusts("172.18.0.0/16", "172.17.255.255"));
        assert!(trusts("192.168.7.64/26", "192.168.7.127"));
        assert!(!trusts("192.168.7.64/26", "192.168.7.128"));
        assert!(trusts("fd00::/8", "fdff::1") && !trusts("fd00::/8", "fc00::1"));
        assert!(trusts("fd12:3456:789a::/48", "fd12:3456:789a:ffff::9"));
        // One family is never in the other's network; a mapped address is an IPv4 one.
        assert!(!trusts("172.18.0.0/16", "fd00::1"));
        assert!(!trusts("fd00::/8", "10.0.0.1"));
        assert!(trusts("172.18.0.0/16", "::ffff:172.18.4.5"));
        assert_eq!(proxy("::ffff:172.18.0.0/112"), proxy("172.18.0.0/16"));
    }

    /// Every private range is accepted whole and refused one bit wider.
    #[test]
    fn a_network_beyond_a_private_range_is_refused() {
        for (range, length) in PRIVATE {
            let whole = proxy(&format!("{range}/{length}"));
            assert!(whole.contains(range), "{range}/{length}");
            let wider = refusal(&format!("{range}/{}", length - 1));
            assert!(wider.contains("not a private network"), "{wider}");
        }
        for public in [
            "0.0.0.0/0",
            "::/0",
            "::ffff:0.0.0.0/96",
            "::ffff:10.0.0.0/90",
            "203.0.113.0/24",
            "2001:db8::/32",
            "0.0.0.0/8",
        ] {
            let why = refusal(public);
            assert!(why.contains("not a private network"), "{why}");
            assert!(why.contains(public), "{why}");
        }
    }

    #[test]
    fn a_slip_is_refused() {
        for text in ["", "localhost", "10.0.0", "10.0.0.1:80", " 10.0.0.1", "/8"] {
            let why = refusal(text);
            assert!(why.contains("neither an address nor a network"), "{why}");
        }
        for text in [
            "10.0.0.0/",
            "10.0.0.0/33",
            "10.0.0.0/+8",
            "fd00::/129",
            "10.0.0.0/8/8",
        ] {
            let why = refusal(text);
            assert!(why.contains("the network's length"), "{why}");
        }
        for text in ["172.18.0.5/16", "fd00::1/8", "::ffff:172.18.0.5/112"] {
            let why = refusal(text);
            assert!(why.contains("not a network's first address"), "{why}");
        }
    }
}
