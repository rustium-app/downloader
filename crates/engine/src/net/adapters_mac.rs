//! macOS: lists network adapters with getifaddrs, finds which have a default route in the
//! kernel routing table (sysctl NET_RT_FLAGS), and names them with System Configuration
//! ("Wi-Fi", "iPhone USB", "USB 10/100/1000 LAN"), the names System Settings shows.
//!
//! macOS keeps one default route per connected service: the primary one plus "scoped" ones
//! (flag RTF_IFSCOPE) for every other interface with a router. A socket pinned with
//! IP_BOUND_IF / IPV6_BOUND_IF (see connector.rs) uses its interface's scoped route, so each
//! interface with a default route is a network a download can use.

use crate::net::mac_rules::{if_type_for, is_ignored_name, parse_default_routes, RouteFamily};
use super::RawAdapter;
use std::collections::{HashMap, HashSet};
use std::ffi::{c_char, c_void, CStr};
use std::io;
use std::net::{Ipv4Addr, Ipv6Addr};
use std::sync::Mutex;

/// What getifaddrs says about one interface, gathered over its entries (one per address).
#[derive(Default)]
struct Entry {
    flags: u32,
    if_index: u32,
    link_type: u8,
    ipv4: Vec<Ipv4Addr>,
    ipv6: Vec<Ipv6Addr>,
}

pub(super) fn list() -> io::Result<Vec<RawAdapter>> {
    let entries = interfaces()?;
    // A failed route dump should not hide every network: fall back to "has an address".
    let v4 = default_routes(libc::AF_INET).ok();
    let v6 = default_routes(libc::AF_INET6).unwrap_or_default();
    let names = sc_names(entries.keys());

    let mut out = Vec::new();
    for (bsd, e) in entries {
        if is_ignored_name(&bsd) {
            continue;
        }
        let (display, sc_type) = names.get(&bsd).cloned().unwrap_or_default();
        let up = e.flags & libc::IFF_UP as u32 != 0 && e.flags & libc::IFF_RUNNING as u32 != 0;
        let point_to_point = e.flags & libc::IFF_POINTOPOINT as u32 != 0;
        let (has_v4, primary) = match &v4 {
            Some(routes) => (routes.has(e.if_index), routes.primary(e.if_index)),
            None => (!point_to_point && !e.ipv4.is_empty(), false),
        };
        out.push(RawAdapter {
            friendly: if display.is_empty() { bsd.clone() } else { display },
            description: format!("{bsd} {sc_type}").trim().to_string(),
            if_type: if_type_for(&bsd, &sc_type, e.link_type, point_to_point),
            if_index: e.if_index,
            up,
            ipv4: e.ipv4,
            has_ipv4_gateway: has_v4,
            ipv6: e.ipv6,
            has_ipv6_gateway: v6.has(e.if_index),
            // macOS has no interface metric; the service order picks the primary route, so the
            // primary interface sorts first and the rest follow by kind (see scan()).
            metric: if primary { 0 } else { 10 },
            // The BSD name (en0, en5) is the stable id: macOS keeps it per device across replugs.
            guid: bsd,
        });
    }
    Ok(out)
}

fn interfaces() -> io::Result<HashMap<String, Entry>> {
    let mut head: *mut libc::ifaddrs = std::ptr::null_mut();
    // SAFETY: getifaddrs fills `head` with a list we free below.
    if unsafe { libc::getifaddrs(&mut head) } != 0 {
        return Err(io::Error::last_os_error());
    }
    let mut map: HashMap<String, Entry> = HashMap::new();
    let mut cur = head;
    while !cur.is_null() {
        // SAFETY: a node of the list getifaddrs returned; it lives until freeifaddrs.
        let ifa = unsafe { &*cur };
        cur = ifa.ifa_next;
        if ifa.ifa_name.is_null() {
            continue;
        }
        // SAFETY: ifa_name is a NUL-terminated C string.
        let name = unsafe { CStr::from_ptr(ifa.ifa_name) }.to_string_lossy().into_owned();
        let e = map.entry(name.clone()).or_default();
        e.flags = ifa.ifa_flags;
        if ifa.ifa_addr.is_null() {
            continue;
        }
        // SAFETY: non-null sockaddr; each cast below follows a check of its family.
        let family = unsafe { (*ifa.ifa_addr).sa_family } as i32;
        match family {
            libc::AF_INET => {
                let sin = unsafe { &*(ifa.ifa_addr as *const libc::sockaddr_in) };
                e.ipv4.push(Ipv4Addr::from(u32::from_be(sin.sin_addr.s_addr)));
            }
            libc::AF_INET6 => {
                let sin6 = unsafe { &*(ifa.ifa_addr as *const libc::sockaddr_in6) };
                e.ipv6.push(Ipv6Addr::from(sin6.sin6_addr.s6_addr));
            }
            libc::AF_LINK => {
                let sdl = unsafe { &*(ifa.ifa_addr as *const libc::sockaddr_dl) };
                e.if_index = u32::from(sdl.sdl_index);
                e.link_type = sdl.sdl_type;
            }
            _ => {}
        }
    }
    // SAFETY: `head` came from getifaddrs and is freed once.
    unsafe { libc::freeifaddrs(head) };
    for (name, e) in map.iter_mut() {
        if e.if_index == 0 {
            if let Ok(c) = std::ffi::CString::new(name.as_str()) {
                // SAFETY: valid NUL-terminated name.
                e.if_index = unsafe { libc::if_nametoindex(c.as_ptr()) };
            }
        }
    }
    Ok(map)
}

/// Interface indexes that have a default route of `family`, read from the kernel routing table.
fn default_routes(family: i32) -> io::Result<RouteFamily> {
    let mut mib = [libc::CTL_NET, libc::PF_ROUTE, 0, family, libc::NET_RT_FLAGS, libc::RTF_GATEWAY];
    // The table can grow between the size query and the read; retry a few times.
    for _ in 0..4 {
        let mut len: libc::size_t = 0;
        // SAFETY: size query: a null buffer asks the kernel for the length.
        let rc = unsafe {
            libc::sysctl(mib.as_mut_ptr(), mib.len() as u32, std::ptr::null_mut(), &mut len, std::ptr::null_mut(), 0)
        };
        if rc != 0 {
            return Err(io::Error::last_os_error());
        }
        len += len / 8 + 512;
        let mut buf = vec![0u8; len];
        // SAFETY: buf is `len` bytes long and writable.
        let rc = unsafe {
            libc::sysctl(
                mib.as_mut_ptr(),
                mib.len() as u32,
                buf.as_mut_ptr() as *mut c_void,
                &mut len,
                std::ptr::null_mut(),
                0,
            )
        };
        if rc == 0 {
            buf.truncate(len);
            return Ok(parse_default_routes(&buf, size_of::<libc::rt_msghdr>(), family as u8));
        }
        let err = io::Error::last_os_error();
        if err.raw_os_error() != Some(libc::ENOMEM) {
            return Err(err);
        }
    }
    Err(io::Error::other("the routing table kept changing"))
}

// System Configuration: the names System Settings shows. Plain C calls; every Get function
// follows Core Foundation's get rule (not owned), CopyAll the create rule (released below).
type CFTypeRef = *const c_void;
type CFIndex = isize;
const UTF8: u32 = 0x0800_0100;

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    fn CFArrayGetCount(array: CFTypeRef) -> CFIndex;
    fn CFArrayGetValueAtIndex(array: CFTypeRef, index: CFIndex) -> CFTypeRef;
    fn CFStringGetCString(string: CFTypeRef, buffer: *mut c_char, size: CFIndex, encoding: u32) -> u8;
    fn CFRelease(cf: CFTypeRef);
}

#[link(name = "SystemConfiguration", kind = "framework")]
extern "C" {
    fn SCNetworkInterfaceCopyAll() -> CFTypeRef;
    fn SCNetworkInterfaceGetBSDName(interface: CFTypeRef) -> CFTypeRef;
    fn SCNetworkInterfaceGetLocalizedDisplayName(interface: CFTypeRef) -> CFTypeRef;
    fn SCNetworkInterfaceGetInterfaceType(interface: CFTypeRef) -> CFTypeRef;
}

fn cf_string(s: CFTypeRef) -> String {
    if s.is_null() {
        return String::new();
    }
    let mut buf = [0 as c_char; 256];
    // SAFETY: `s` is a CFString; buf is 256 bytes and the call NUL-terminates on success.
    if unsafe { CFStringGetCString(s, buf.as_mut_ptr(), buf.len() as CFIndex, UTF8) } == 0 {
        return String::new();
    }
    // SAFETY: NUL-terminated by CFStringGetCString.
    unsafe { CStr::from_ptr(buf.as_ptr()) }.to_string_lossy().into_owned()
}

/// BSD name to (display name, System Configuration interface type).
type Names = HashMap<String, (String, String)>;

/// The names, and every BSD name already asked about.
static CACHE: Mutex<Option<(Names, HashSet<String>)>> = Mutex::new(None);

/// BSD name to (display name, interface type), cached: the scan runs every few seconds, and
/// System Configuration is asked again only when an interface it has not named appears.
fn sc_names<'a>(bsd_names: impl Iterator<Item = &'a String>) -> Names {
    let wanted: HashSet<String> = bsd_names.filter(|n| !is_ignored_name(n)).cloned().collect();
    let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((names, seen)) = cache.as_ref() {
        if wanted.is_subset(seen) {
            return names.clone();
        }
    }
    let mut names = HashMap::new();
    // SAFETY: CopyAll returns an owned CFArray (or null), released once below.
    let all = unsafe { SCNetworkInterfaceCopyAll() };
    if !all.is_null() {
        // SAFETY: `all` is a CFArray of SCNetworkInterface.
        let count = unsafe { CFArrayGetCount(all) };
        for i in 0..count {
            // SAFETY: index in range; values are borrowed from the array.
            let iface = unsafe { CFArrayGetValueAtIndex(all, i) };
            if iface.is_null() {
                continue;
            }
            // SAFETY: get-rule strings borrowed from the interface, read before `all` is released.
            let bsd = cf_string(unsafe { SCNetworkInterfaceGetBSDName(iface) });
            if bsd.is_empty() {
                continue;
            }
            let display = cf_string(unsafe { SCNetworkInterfaceGetLocalizedDisplayName(iface) });
            let kind = cf_string(unsafe { SCNetworkInterfaceGetInterfaceType(iface) });
            names.insert(bsd, (display, kind));
        }
        // SAFETY: releases the array CopyAll created.
        unsafe { CFRelease(all) };
    }
    // Interfaces System Configuration does not list (tunnels) count as seen, so they do not
    // trigger a fresh query on every scan.
    let mut seen = wanted;
    seen.extend(names.keys().cloned());
    *cache = Some((names.clone(), seen));
    names
}
