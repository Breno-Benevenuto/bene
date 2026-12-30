//! Endereço de escuta e IPs úteis para festas VPN/LAN (sem expor à internet pública).

use std::net::{Ipv4Addr, SocketAddr, UdpSocket};

const DEFAULT_PORT: u16 = 8787;

/// Porta padrão do `bene-server`.
pub fn default_port() -> u16 {
    DEFAULT_PORT
}

/// `BENE_ADDR` se definido; senão `0.0.0.0:8787` com `BENE_LAN=1`, caso contrário `127.0.0.1:8787`.
pub fn default_listen_addr() -> SocketAddr {
    resolve_listen_addr(
        std::env::var("BENE_ADDR").ok().as_deref(),
        std::env::var("BENE_LAN").ok().as_deref(),
    )
}

fn resolve_listen_addr(bene_addr: Option<&str>, bene_lan: Option<&str>) -> SocketAddr {
    if let Some(raw) = bene_addr {
        if let Ok(addr) = raw.parse::<SocketAddr>() {
            return addr;
        }
    }
    let lan = bene_lan
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    if lan {
        SocketAddr::from(([0, 0, 0, 0], DEFAULT_PORT))
    } else {
        SocketAddr::from(([127, 0, 0, 1], DEFAULT_PORT))
    }
}

/// IP “de saída” típico (útil em máquina com uma interface principal).
pub fn primary_ipv4() -> Option<Ipv4Addr> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("8.8.8.8:80").ok()?;
    match socket.local_addr().ok()?.ip() {
        std::net::IpAddr::V4(v4) if !v4.is_loopback() => Some(v4),
        _ => None,
    }
}

/// IPv4 para convidar amigos na VPN/LAN: prioriza Tailscale (`100.x`), depois RFC1918, depois primary.
pub fn party_join_ipv4s() -> Vec<Ipv4Addr> {
    let mut from_iface = iface_global_ipv4s();
    from_iface.sort_by_key(|ip| join_ip_priority(ip));
    from_iface.dedup();
    if from_iface.is_empty() {
        if let Some(p) = primary_ipv4() {
            from_iface.push(p);
        }
    }
    from_iface
}

fn join_ip_priority(ip: &Ipv4Addr) -> u8 {
    let o = ip.octets();
    if o[0] == 100 {
        return 0;
    }
    if ip.is_private() {
        return 1;
    }
    2
}

fn iface_global_ipv4s() -> Vec<Ipv4Addr> {
    #[cfg(unix)]
    {
        parse_ip_addr_show_global()
    }
    #[cfg(not(unix))]
    {
        Vec::new()
    }
}

#[cfg(unix)]
fn parse_ip_addr_show_global() -> Vec<Ipv4Addr> {
    use std::process::Command;
    let Some(out) = Command::new("ip")
        .args(["-4", "-o", "addr", "show", "scope", "global"])
        .output()
        .ok()
    else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let mut ips = Vec::new();
    for line in text.lines() {
        let Some(inet) = line.split_whitespace().find(|p| p.contains('/')) else {
            continue;
        };
        let ip_str = inet.split('/').next().unwrap_or("");
        if let Ok(ip) = ip_str.parse::<Ipv4Addr>() {
            if !ip.is_loopback() {
                ips.push(ip);
            }
        }
    }
    ips
}

/// Monta URLs `http://IP:porta` para exibir no `create` / `host`.
pub fn join_api_urls(port: u16) -> Vec<String> {
    party_join_ipv4s()
        .into_iter()
        .map(|ip| format!("http://{ip}:{port}"))
        .collect()
}

/// Extrai porta de uma base `http://host:port` ou devolve a padrão.
pub fn port_from_api_base(base: &str) -> u16 {
    let trimmed = base.trim().trim_end_matches('/');
    let after_scheme = trimmed
        .strip_prefix("http://")
        .or_else(|| trimmed.strip_prefix("https://"))
        .unwrap_or(trimmed);
    let host_port = after_scheme.split('/').next().unwrap_or(after_scheme);
    if let Some((_host, port)) = host_port.rsplit_once(':') {
        if let Ok(p) = port.parse::<u16>() {
            return p;
        }
    }
    DEFAULT_PORT
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_listen_local_without_lan() {
        let addr = resolve_listen_addr(None, None);
        assert_eq!(addr.ip().to_string(), "127.0.0.1");
        assert_eq!(addr.port(), 8787);
    }

    #[test]
    fn resolve_listen_all_interfaces_with_lan() {
        let addr = resolve_listen_addr(None, Some("1"));
        assert_eq!(addr.ip().to_string(), "0.0.0.0");
    }

    #[test]
    fn bene_addr_overrides_lan() {
        let addr = resolve_listen_addr(Some("192.168.1.1:9000"), Some("1"));
        assert_eq!(addr.to_string(), "192.168.1.1:9000");
    }

    #[test]
    fn port_from_base() {
        assert_eq!(port_from_api_base("http://127.0.0.1:8787"), 8787);
        assert_eq!(port_from_api_base("http://100.64.0.1:9999/v1"), 9999);
    }

    #[test]
    fn tailscale_ip_sorts_first() {
        let mut ips = vec![
            Ipv4Addr::new(192, 168, 1, 5),
            Ipv4Addr::new(100, 120, 30, 40),
        ];
        ips.sort_by_key(|ip| join_ip_priority(ip));
        assert_eq!(ips[0].octets()[0], 100);
    }
}