//! A few registry calls, all under HKEY_CURRENT_USER unless a reading falls
//! back to HKEY_CLASSES_ROOT (the merged view Explorer sees).

use std::io;
use std::os::windows::ffi::OsStrExt as _;

use windows_sys::Win32::Foundation::ERROR_SUCCESS;
use windows_sys::Win32::System::Registry::{
    HKEY, HKEY_CLASSES_ROOT, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WRITE, REG_NONE,
    REG_OPTION_NON_VOLATILE, REG_SZ, RRF_RT_REG_SZ, RegCloseKey, RegCreateKeyExW, RegDeleteKeyValueW,
    RegDeleteTreeW, RegEnumKeyExW, RegGetValueW, RegOpenKeyExW, RegSetValueExW,
};

fn wide(text: &str) -> Vec<u16> {
    std::ffi::OsStr::new(text).encode_wide().chain(Some(0)).collect()
}

fn check(code: u32) -> io::Result<()> {
    if code == ERROR_SUCCESS {
        Ok(())
    } else {
        Err(io::Error::from_raw_os_error(code as i32))
    }
}

/// Which hive a key lives in.
#[derive(Clone, Copy, Debug)]
pub enum Hive {
    User,
    Machine,
    Classes,
}

impl Hive {
    fn root(self) -> HKEY {
        match self {
            Hive::User => HKEY_CURRENT_USER,
            Hive::Machine => HKEY_LOCAL_MACHINE,
            Hive::Classes => HKEY_CLASSES_ROOT,
        }
    }
}

/// Reads a string value (`None` for the key's default value).
pub fn get(hive: Hive, key: &str, name: Option<&str>) -> Option<String> {
    let key = wide(key);
    let name = name.map(wide);
    let name_ptr = name.as_ref().map_or(std::ptr::null(), |n| n.as_ptr());
    let mut size = 0u32;
    unsafe {
        if RegGetValueW(hive.root(), key.as_ptr(), name_ptr, RRF_RT_REG_SZ, std::ptr::null_mut(), std::ptr::null_mut(), &mut size)
            != ERROR_SUCCESS
        {
            return None;
        }
        let mut buf = vec![0u16; (size as usize).div_ceil(2) + 1];
        let mut size = (buf.len() * 2) as u32;
        if RegGetValueW(hive.root(), key.as_ptr(), name_ptr, RRF_RT_REG_SZ, std::ptr::null_mut(), buf.as_mut_ptr().cast(), &mut size)
            != ERROR_SUCCESS
        {
            return None;
        }
        let len = buf.iter().position(|c| *c == 0).unwrap_or(buf.len());
        Some(String::from_utf16_lossy(&buf[..len]))
    }
}

/// Whether a key exists.
pub fn exists(hive: Hive, key: &str) -> bool {
    let key = wide(key);
    let mut handle: HKEY = std::ptr::null_mut();
    unsafe {
        let found = RegOpenKeyExW(hive.root(), key.as_ptr(), 0, KEY_READ, &mut handle) == ERROR_SUCCESS;
        if found {
            RegCloseKey(handle);
        }
        found
    }
}

fn write(key: &str, name: Option<&str>, kind: u32, data: &[u8]) -> io::Result<()> {
    let key = wide(key);
    let name = name.map(wide);
    let mut handle: HKEY = std::ptr::null_mut();
    unsafe {
        check(RegCreateKeyExW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            0,
            std::ptr::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            std::ptr::null(),
            &mut handle,
            std::ptr::null_mut(),
        ))?;
        let result = RegSetValueExW(
            handle,
            name.as_ref().map_or(std::ptr::null(), |n| n.as_ptr()),
            0,
            kind,
            data.as_ptr(),
            data.len() as u32,
        );
        RegCloseKey(handle);
        check(result)
    }
}

/// Sets a string value under HKCU. Returns whether it changed.
pub fn set(key: &str, name: Option<&str>, value: &str) -> io::Result<bool> {
    if get(Hive::User, key, name).as_deref() == Some(value) {
        return Ok(false);
    }
    let data: Vec<u8> = wide(value).iter().flat_map(|c| c.to_le_bytes()).collect();
    write(key, name, REG_SZ, &data)?;
    Ok(true)
}

/// An empty REG_NONE value, the way Windows lists "Open with" choices.
pub fn set_marker(key: &str, name: &str) -> io::Result<()> {
    write(key, Some(name), REG_NONE, &[])
}

/// Deletes a key and everything under it (HKCU). Missing keys are fine.
pub fn delete_tree(key: &str) -> io::Result<()> {
    let key = wide(key);
    match unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, key.as_ptr()) } {
        ERROR_SUCCESS | 2 => Ok(()),
        code => check(code),
    }
}

/// Deletes one value (HKCU). Missing values are fine.
pub fn delete_value(key: &str, name: &str) -> io::Result<()> {
    let (key, name) = (wide(key), wide(name));
    match unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr()) } {
        ERROR_SUCCESS | 2 => Ok(()),
        code => check(code),
    }
}

/// The names of a key's subkeys.
pub fn subkeys(hive: Hive, key: &str) -> Vec<String> {
    let key = wide(key);
    let mut handle: HKEY = std::ptr::null_mut();
    let mut names = Vec::new();
    unsafe {
        if RegOpenKeyExW(hive.root(), key.as_ptr(), 0, KEY_READ, &mut handle) != ERROR_SUCCESS {
            return names;
        }
        for index in 0.. {
            let mut buf = [0u16; 256];
            let mut len = buf.len() as u32;
            let code = RegEnumKeyExW(
                handle,
                index,
                buf.as_mut_ptr(),
                &mut len,
                std::ptr::null(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            );
            if code != ERROR_SUCCESS {
                break;
            }
            names.push(String::from_utf16_lossy(&buf[..len as usize]));
        }
        RegCloseKey(handle);
    }
    names
}
