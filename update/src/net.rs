//! Asks one server for one file, through the part of Windows made for it. That
//! brings the proxy and the certificates of the computer along, and weighs nothing.

use std::{ffi::c_void, io};
use windows::{
    core::{w, HSTRING, PCWSTR},
    Win32::Networking::WinHttp::*,
};

struct Handle(*mut c_void);

impl Handle {
    fn new(handle: *mut c_void) -> io::Result<Handle> {
        if handle.is_null() {
            return Err(io::Error::last_os_error());
        }
        Ok(Handle(handle))
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        let _ = unsafe { WinHttpCloseHandle(self.0) };
    }
}

/// `https://name[:port]/path` in its parts: is it safe, name, port, path.
fn split(url: &str) -> Option<(bool, &str, u16, &str)> {
    let (safe, rest) = match url.strip_prefix("https://") {
        Some(rest) => (true, rest),
        // Only ever this computer itself, to try updates out.
        None => (
            false,
            url.strip_prefix("http://")
                .filter(|rest| rest.starts_with("127.0.0.1:"))?,
        ),
    };
    let (host, path) = rest.split_at(rest.find('/')?);
    let (name, port) = match host.split_once(':') {
        Some((name, port)) => (name, port.parse().ok()?),
        None => (host, 443),
    };
    (!name.is_empty()).then_some((safe, name, port, path))
}

/// Hands the file over piece by piece, and gives up past `most` bytes.
pub fn fetch(url: &str, most: u64, take: &mut dyn FnMut(&[u8]) -> io::Result<()>) -> io::Result<()> {
    let wrong = |what: String| io::Error::new(io::ErrorKind::InvalidData, what);
    let (safe, name, port, path) = split(url).ok_or_else(|| wrong(format!("not an address: {url}")))?;
    unsafe {
        // Says the name of the program and nothing about the computer or its user.
        let session = Handle::new(WinHttpOpen(
            w!("RE Arrange"),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        ))?;
        WinHttpSetTimeouts(session.0, 15_000, 15_000, 15_000, 30_000)?;
        let server = Handle::new(WinHttpConnect(session.0, &HSTRING::from(name), port, 0))?;
        let ask = Handle::new(WinHttpOpenRequest(
            server.0,
            w!("GET"),
            &HSTRING::from(path),
            PCWSTR::null(),
            PCWSTR::null(),
            std::ptr::null(),
            WINHTTP_FLAG_REFRESH
                | if safe {
                    WINHTTP_FLAG_SECURE
                } else {
                    WINHTTP_OPEN_REQUEST_FLAGS(0)
                },
        ))?;
        // No cookies: every visit looks like any other.
        let no_cookies = WINHTTP_DISABLE_COOKIES.to_ne_bytes();
        WinHttpSetOption(Some(ask.0), WINHTTP_OPTION_DISABLE_FEATURE, Some(&no_cookies))?;
        WinHttpSendRequest(ask.0, None, None, 0, 0, 0)?;
        WinHttpReceiveResponse(ask.0, std::ptr::null_mut())?;
        let (mut status, mut len) = (0u32, 4u32);
        WinHttpQueryHeaders(
            ask.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            PCWSTR::null(),
            Some((&raw mut status).cast()),
            &mut len,
            std::ptr::null_mut(),
        )?;
        if status != 200 {
            return Err(wrong(format!("the server answered {status}")));
        }
        let (mut piece, mut all) = (vec![0u8; 64 << 10], 0u64);
        loop {
            let mut got = 0;
            WinHttpReadData(ask.0, piece.as_mut_ptr().cast(), piece.len() as u32, &mut got)?;
            if got == 0 {
                return Ok(());
            }
            all += got as u64;
            if all > most {
                return Err(wrong(format!("longer than {most} bytes")));
            }
            take(&piece[..got as usize])?;
        }
    }
}

#[test]
fn addresses() {
    assert_eq!(split("https://a.b/c/d.txt?1"), Some((true, "a.b", 443, "/c/d.txt?1")));
    assert_eq!(split("http://127.0.0.1:81/x"), Some((false, "127.0.0.1", 81, "/x")));
    for bad in [
        "",
        "http://a.b/c",
        "http://127.0.0.1.evil.com/x",
        "ftp://a/b",
        "https:///x",
        "https://a",
        "https://a:b/c",
    ] {
        assert_eq!(split(bad), None, "{bad}");
    }
}
