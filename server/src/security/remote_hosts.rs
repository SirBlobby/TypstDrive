use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, ToSocketAddrs};

fn allows_private_addresses() -> bool {
    std::env::var("REMOTE_URLS_ALLOW_PRIVATE").map(|value| value.eq_ignore_ascii_case("true") || value == "1").unwrap_or(false)
}

fn embedded_ipv4(high: u16, low: u16) -> IpAddr {
    let [first, second] = high.to_be_bytes();
    let [third, fourth] = low.to_be_bytes();
    IpAddr::V4(Ipv4Addr::new(first, second, third, fourth))
}

fn is_public_ipv6(address: &Ipv6Addr) -> bool {
    let segments = address.segments();
    match segments {
        [0, 0, 0, 0, 0, 0xffff, high, low] | [0, 0, 0, 0, 0xffff, 0, high, low] | [0x64, 0xff9b, 0, 0, 0, 0, high, low] | [0x2002, high, low, ..] => {
            is_public_address(&embedded_ipv4(high, low))
        }
        [0, 0, 0, 0, 0, 0, ..] | [0x64, 0xff9b, 1, ..] | [0x2001, 0, ..] | [0x2001, 0xdb8, ..] => false,
        [first, ..] => {
            let unique_local = (first & 0xfe00) == 0xfc00;
            let link_or_site_local = (first & 0xff80) == 0xfe80;
            !(address.is_multicast() || unique_local || link_or_site_local)
        }
    }
}

fn is_public_address(address: &IpAddr) -> bool {
    match address {
        IpAddr::V4(address) => {
            let [first, second, ..] = address.octets();
            let shared_address_space = first == 100 && (second & 0xc0) == 64;
            !(address.is_private()
                || address.is_loopback()
                || address.is_link_local()
                || address.is_broadcast()
                || address.is_documentation()
                || address.is_unspecified()
                || address.is_multicast()
                || first == 0
                || first >= 240
                || shared_address_space)
        }
        IpAddr::V6(address) => is_public_ipv6(address),
    }
}

pub fn resolve_remote_host(host_and_port: &str) -> std::io::Result<Vec<SocketAddr>> {
    let addresses: Vec<SocketAddr> = host_and_port.to_socket_addrs()?.collect();
    if allows_private_addresses() {
        return Ok(addresses);
    }
    let public: Vec<SocketAddr> = addresses.into_iter().filter(|address| is_public_address(&address.ip())).collect();
    if public.is_empty() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::PermissionDenied,
            "remote files must be on a public address",
        ));
    }
    Ok(public)
}

#[cfg(test)]
mod tests {
    use super::is_public_address;

    fn is_public(address: &str) -> bool {
        is_public_address(&address.parse().unwrap())
    }

    #[test]
    fn private_ipv4_inside_ipv6_is_refused() {
        for address in ["::ffff:10.0.0.1", "::127.0.0.1", "64:ff9b::7f00:1", "64:ff9b:1::a00:1", "2002:a00:1::", "2001:0:1::", "fec0::1", "fe80::1", "fd00::1", "::1", "::"] {
            assert!(!is_public(address), "{address}");
        }
    }

    #[test]
    fn public_addresses_are_accepted() {
        for address in ["8.8.8.8", "::ffff:8.8.8.8", "64:ff9b::808:808", "2606:4700:4700::1111"] {
            assert!(is_public(address), "{address}");
        }
    }
}
