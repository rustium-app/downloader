//! Who may call (this computer and the home network only), the computer's
//! home network address for the pairing code, and the computer's name.

use std::net::{IpAddr, Ipv4Addr, UdpSocket};

/// Callers the link answers: this computer and private home network
/// addresses. Anything from the internet is dropped without a reply.
pub fn peer_allowed(ip: IpAddr) -> bool {
    let home = |v4: Ipv4Addr| v4.is_loopback() || v4.is_private() || v4.is_link_local();
    match ip {
        IpAddr::V4(v4) => home(v4),
        IpAddr::V6(v6) => v6.is_loopback() || v6.to_ipv4_mapped().is_some_and(home),
    }
}

/// Adapters that never reach the home Wi-Fi: WSL, Hyper-V, VM and VPN adapters.
fn is_virtual_adapter(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    [
        "vethernet", "wsl", "hyper-v", "virtualbox", "vboxnet", "vmware", "docker", "loopback", "npcap",
        "zerotier", "tailscale", "bluetooth",
    ]
    .iter()
    .any(|k| n.contains(k))
}

/// The address a phone on the same Wi-Fi reaches this computer at: the
/// private IPv4 address of the adapter that carries the default route, or
/// else the first private address of a physical adapter that is up.
pub fn lan_address() -> Option<Ipv4Addr> {
    let mut found: Vec<Ipv4Addr> = Vec::new();
    for i in if_addrs::get_if_addrs().ok()? {
        if !i.is_oper_up() || i.is_loopback() || is_virtual_adapter(&i.name) {
            continue;
        }
        if let if_addrs::IfAddr::V4(v4) = &i.addr {
            if v4.ip.is_private() && !found.contains(&v4.ip) {
                found.push(v4.ip);
            }
        }
    }
    match route_source() {
        Some(primary) if found.contains(&primary) => Some(primary),
        _ => found.first().copied(),
    }
}

/// The local address the system would send from to reach the internet. No
/// packet is sent: connecting a UDP socket only looks the route up.
fn route_source() -> Option<Ipv4Addr> {
    let sock = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
    sock.connect((Ipv4Addr::new(8, 8, 8, 8), 9)).ok()?;
    match sock.local_addr().ok()?.ip() {
        IpAddr::V4(v4) => Some(v4),
        IpAddr::V6(_) => None,
    }
}

/// The computer's name as its owner wrote it, for the phone's list.
pub fn computer_name() -> String {
    let name = system_name().map(|n| n.trim().to_string()).filter(|n| !n.is_empty());
    name.unwrap_or_else(|| "Computer".to_string())
}

#[cfg(windows)]
fn system_name() -> Option<String> {
    use windows_sys::Win32::System::SystemInformation::{ComputerNameDnsHostname, GetComputerNameExW};
    let mut buf = [0u16; 256];
    let mut len = buf.len() as u32;
    // SAFETY: the buffer is valid for `len` UTF-16 units, and `len` is updated to the length written.
    let ok = unsafe { GetComputerNameExW(ComputerNameDnsHostname, buf.as_mut_ptr(), &mut len) };
    if ok == 0 {
        return std::env::var("COMPUTERNAME").ok();
    }
    Some(String::from_utf16_lossy(&buf[..len as usize]))
}

#[cfg(target_os = "macos")]
fn system_name() -> Option<String> {
    let out = std::process::Command::new("/usr/sbin/scutil").args(["--get", "ComputerName"]).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

#[cfg(not(any(windows, target_os = "macos")))]
fn system_name() -> Option<String> {
    std::env::var("HOSTNAME").ok().or_else(|| std::fs::read_to_string("/etc/hostname").ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_home_callers() {
        assert!(peer_allowed("127.0.0.1".parse().unwrap()));
        assert!(peer_allowed("192.168.1.24".parse().unwrap()));
        assert!(peer_allowed("10.0.0.7".parse().unwrap()));
        assert!(peer_allowed("172.20.1.2".parse().unwrap()));
        assert!(peer_allowed("169.254.3.4".parse().unwrap()));
        assert!(peer_allowed("::1".parse().unwrap()));
        assert!(!peer_allowed("8.8.8.8".parse().unwrap()));
        assert!(!peer_allowed("100.64.0.1".parse().unwrap()));
        assert!(!peer_allowed("2001:db8::1".parse().unwrap()));
    }

    #[test]
    fn virtual_adapters_are_skipped() {
        assert!(is_virtual_adapter("vEthernet (WSL)"));
        assert!(is_virtual_adapter("Tailscale"));
        assert!(!is_virtual_adapter("Wi-Fi"));
    }

    #[test]
    fn has_a_name() {
        assert!(!computer_name().is_empty());
    }
}
