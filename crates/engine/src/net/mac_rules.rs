//! macOS adapter rules as plain functions over bytes and names, so they are unit-tested on
//! every platform (adapters_mac.rs feeds them what the system reports).

use super::classify::{IF_TYPE_ETHERNET, IF_TYPE_LOOPBACK, IF_TYPE_PPP, IF_TYPE_TUNNEL, IF_TYPE_WIFI};
use std::collections::HashMap;

// <net/route.h> on Darwin.
const RTM_VERSION: u8 = 5;
const RTF_UP: i32 = 0x1;
const RTF_GATEWAY: i32 = 0x2;
const RTF_HOST: i32 = 0x4;
const RTF_IFSCOPE: i32 = 0x0100_0000;
const RTA_DST: i32 = 0x1;
const RTA_NETMASK: i32 = 0x4;
/// RTA_DST .. RTA_BRD: the sockaddrs that may follow a message header, in this order.
const RTAX_MAX: u32 = 8;
const AF_INET: u8 = 2;

/// Interfaces with a default route of one address family.
#[derive(Debug, Default, Clone)]
pub(crate) struct RouteFamily {
    /// Interface index to "has an unscoped (primary) default route".
    by_index: HashMap<u32, bool>,
}

impl RouteFamily {
    pub(crate) fn has(&self, if_index: u32) -> bool {
        if_index != 0 && self.by_index.contains_key(&if_index)
    }

    /// The interface holds the system's primary default route (the first service in order).
    pub(crate) fn primary(&self, if_index: u32) -> bool {
        self.by_index.get(&if_index).copied().unwrap_or(false)
    }
}

/// Darwin pads each sockaddr in a routing message to 4 bytes; an empty one still takes 4.
fn padded(len: usize) -> usize {
    if len == 0 {
        4
    } else {
        1 + ((len - 1) | 3)
    }
}

/// Reads a sysctl NET_RT_FLAGS dump and keeps the default routes (0.0.0.0/0 or ::/0) of
/// `family` (2 for IPv4, 30 for IPv6). `header_len` is size_of::<rt_msghdr>() (92).
pub(crate) fn parse_default_routes(buf: &[u8], header_len: usize, family: u8) -> RouteFamily {
    let mut out = RouteFamily::default();
    // Where the address starts inside sockaddr_in (4) and sockaddr_in6 (8).
    let addr_at = if family == AF_INET { 4 } else { 8 };
    let mut at = 0;
    while at + header_len <= buf.len() {
        let msg_len = u16::from_ne_bytes([buf[at], buf[at + 1]]) as usize;
        if msg_len < header_len || at + msg_len > buf.len() {
            break;
        }
        let msg = &buf[at..at + msg_len];
        at += msg_len;
        let version = msg[2];
        let index = u16::from_ne_bytes([msg[4], msg[5]]) as u32;
        let flags = i32::from_ne_bytes([msg[8], msg[9], msg[10], msg[11]]);
        let addrs = i32::from_ne_bytes([msg[12], msg[13], msg[14], msg[15]]);
        if version != RTM_VERSION
            || index == 0
            || flags & (RTF_UP | RTF_GATEWAY) != RTF_UP | RTF_GATEWAY
            || flags & RTF_HOST != 0
            || addrs & RTA_DST == 0
        {
            continue;
        }
        let (mut dst, mut mask) = (None, None);
        let mut off = header_len;
        for bit in 0..RTAX_MAX {
            let flag = 1 << bit;
            if addrs & flag == 0 {
                continue;
            }
            let Some(&sa_len) = msg.get(off) else { break };
            let end = (off + sa_len as usize).min(msg.len());
            let sa = &msg[off..end];
            if flag == RTA_DST {
                dst = Some(sa);
            } else if flag == RTA_NETMASK {
                mask = Some(sa);
            }
            off += padded(sa_len as usize);
        }
        let Some(dst) = dst else { continue };
        if dst.len() < 2 || dst[1] != family || !zero_from(dst, addr_at) {
            continue;
        }
        // The default route's mask is empty or all zero; any set bit makes it a narrower route.
        if mask.is_some_and(|m| !zero_from(m, addr_at)) {
            continue;
        }
        let primary = flags & RTF_IFSCOPE == 0;
        let entry = out.by_index.entry(index).or_insert(false);
        *entry |= primary;
    }
    out
}

/// The bytes from `from` on are zero (bytes the sockaddr leaves out count as zero).
fn zero_from(sa: &[u8], from: usize) -> bool {
    sa.iter().skip(from).all(|b| *b == 0)
}

/// Interfaces that are never a way to the internet: loopback, Apple's peer-to-peer Wi-Fi
/// (awdl, llw), the hotspot access point, bridges, VM and capture taps, the T2 link.
pub(crate) fn is_ignored_name(bsd: &str) -> bool {
    const IGNORED: &[&str] = &[
        "lo", "gif", "stf", "awdl", "llw", "ap", "bridge", "anpi", "vmenet", "vmnet", "pktap",
        "iptap", "fw", "XHC",
    ];
    let base = bsd.trim_end_matches(|c: char| c.is_ascii_digit());
    IGNORED.contains(&base)
}

/// The IANA interface type classify() expects, from System Configuration's interface type
/// ("IEEE80211", "Ethernet", "PPP"), the BSD name and the link-layer type.
pub(crate) fn if_type_for(bsd: &str, sc_type: &str, link_type: u8, point_to_point: bool) -> u32 {
    let base = bsd.trim_end_matches(|c: char| c.is_ascii_digit());
    if matches!(base, "utun" | "ipsec" | "tun" | "tap" | "wg" | "ppp") || point_to_point {
        return if base == "ppp" { IF_TYPE_PPP } else { IF_TYPE_TUNNEL };
    }
    match sc_type {
        "IEEE80211" => IF_TYPE_WIFI,
        "Ethernet" | "Bond" | "VLAN" | "Bluetooth" => IF_TYPE_ETHERNET,
        "PPP" | "L2TP" | "PPTP" => IF_TYPE_PPP,
        "IPSec" | "VPN" => IF_TYPE_TUNNEL,
        _ => match link_type as u32 {
            0 => IF_TYPE_ETHERNET,
            t if t == IF_TYPE_LOOPBACK => IF_TYPE_LOOPBACK,
            t => t,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::net::classify::{classify, Class};
    use crate::types::NetworkKind;

    const HDR: usize = 92;
    const AF_INET6: u8 = 30;

    /// One routing message: header with index and flags, then the given sockaddrs.
    fn message(index: u16, flags: i32, addrs: i32, sockaddrs: &[Vec<u8>]) -> Vec<u8> {
        let mut m = vec![0u8; HDR];
        m[2] = RTM_VERSION;
        m[4..6].copy_from_slice(&index.to_ne_bytes());
        m[8..12].copy_from_slice(&flags.to_ne_bytes());
        m[12..16].copy_from_slice(&addrs.to_ne_bytes());
        for sa in sockaddrs {
            let mut sa = sa.clone();
            let len = padded(sa.len());
            sa.resize(len, 0);
            m.extend(sa);
        }
        let total = m.len() as u16;
        m[0..2].copy_from_slice(&total.to_ne_bytes());
        m
    }

    fn sin(ip: [u8; 4]) -> Vec<u8> {
        let mut sa = vec![16, AF_INET, 0, 0];
        sa.extend(ip);
        sa.extend([0u8; 8]);
        sa
    }

    fn sin6(first: u8) -> Vec<u8> {
        let mut sa = vec![28, AF_INET6, 0, 0, 0, 0, 0, 0];
        let mut addr = [0u8; 16];
        addr[0] = first;
        sa.extend(addr);
        sa.extend([0u8; 4]);
        sa
    }

    const DGM: i32 = 0x1 | 0x2 | 0x4; // RTA_DST | RTA_GATEWAY | RTA_NETMASK
    const UG: i32 = RTF_UP | RTF_GATEWAY;

    #[test]
    fn finds_primary_and_scoped_default_routes() {
        let mut dump = Vec::new();
        // Primary default via en0 (index 4): empty netmask, as macOS reports it.
        dump.extend(message(4, UG, DGM, &[sin([0; 4]), sin([192, 168, 1, 1]), vec![]]));
        // Scoped default via the iPhone (index 12).
        dump.extend(message(12, UG | RTF_IFSCOPE, DGM, &[sin([0; 4]), sin([172, 20, 10, 1]), vec![]]));
        // A 10.0.0.0/8 route via a VPN gateway (index 20) is not a default route.
        dump.extend(message(20, UG, DGM, &[sin([10, 0, 0, 0]), sin([10, 8, 0, 1]), vec![5, 0, 0, 0, 255]]));
        // A host route through a gateway is not either.
        dump.extend(message(21, UG | RTF_HOST, 0x3, &[sin([0; 4]), sin([1, 1, 1, 1])]));
        let routes = parse_default_routes(&dump, HDR, AF_INET);
        assert!(routes.has(4) && routes.primary(4));
        assert!(routes.has(12) && !routes.primary(12));
        assert!(!routes.has(20) && !routes.has(21) && !routes.has(0));
    }

    #[test]
    fn a_zero_netmask_with_a_family_byte_is_still_default() {
        let dump = message(7, UG | RTF_IFSCOPE, DGM, &[sin([0; 4]), sin([10, 0, 0, 1]), vec![8, 0, 0, 0, 0, 0, 0, 0]]);
        assert!(parse_default_routes(&dump, HDR, AF_INET).has(7));
    }

    #[test]
    fn ipv6_default_routes() {
        let mut dump = message(4, UG, DGM, &[sin6(0), sin6(0xfe), vec![]]);
        dump.extend(message(9, UG, DGM, &[sin6(0x20), sin6(0xfe), vec![]]));
        let routes = parse_default_routes(&dump, HDR, AF_INET6);
        assert!(routes.has(4));
        assert!(!routes.has(9), "2000::/x is not a default route");
        assert!(!parse_default_routes(&dump, HDR, AF_INET).has(4), "families stay apart");
    }

    #[test]
    fn broken_dumps_stop_cleanly() {
        let mut dump = message(4, UG, DGM, &[sin([0; 4]), sin([192, 168, 1, 1]), vec![]]);
        dump.truncate(dump.len() - 3);
        assert!(!parse_default_routes(&dump, HDR, AF_INET).has(4));
        assert!(!parse_default_routes(&[1, 2, 3], HDR, AF_INET).has(4));
    }

    #[test]
    fn ignored_names() {
        for name in ["lo0", "awdl0", "llw0", "ap1", "bridge0", "anpi0", "gif0", "stf0", "vmenet3"] {
            assert!(is_ignored_name(name), "{name}");
        }
        for name in ["en0", "en5", "utun3", "ppp0"] {
            assert!(!is_ignored_name(name), "{name}");
        }
    }

    #[test]
    fn mac_interfaces_classify_like_windows_ones() {
        let net = |bsd: &str, display: &str, sc: &str| {
            let t = if_type_for(bsd, sc, 6, false);
            classify(t, display, &format!("{bsd} {sc}"))
        };
        assert_eq!(net("en0", "Wi-Fi", "IEEE80211"), Class::Net(NetworkKind::WiFi));
        assert_eq!(net("en7", "USB 10/100/1000 LAN", "Ethernet"), Class::Net(NetworkKind::Ethernet));
        assert_eq!(net("en8", "AX88179A", "Ethernet"), Class::Net(NetworkKind::Ethernet));
        assert_eq!(net("en9", "iPhone USB", "Ethernet"), Class::Net(NetworkKind::Phone));
        assert_eq!(net("en4", "Bluetooth PAN", "Ethernet"), Class::Net(NetworkKind::Phone));
        assert_eq!(net("en6", "SAMSUNG Android", "Ethernet"), Class::Net(NetworkKind::Phone));
        assert_eq!(classify(if_type_for("utun4", "", 1, true), "utun4", "utun4"), Class::Vpn);
        assert_eq!(classify(if_type_for("ppp0", "PPP", 23, true), "ppp0", "ppp0 PPP"), Class::Vpn);
    }
}
