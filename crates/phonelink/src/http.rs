//! Just enough HTTP/1.1 for the phone: one request per connection, a JSON
//! body with Content-Length, a JSON reply, then the connection closes.

use std::io::{self, Read, Write};

/// Most bytes of the request line and headers.
const MOST_HEAD: usize = 16 * 1024;
/// Most bytes of a request body (a link is far below this).
const MOST_BODY: usize = 64 * 1024;

#[derive(Debug)]
pub struct Request {
    pub method: String,
    pub path: String,
    headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl Request {
    /// A header's value; names match whatever their case.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str())
    }
}

/// Reads one request. An error means the caller gets 400 (or nothing, if
/// the connection is already gone).
pub fn read_request(stream: &mut impl Read) -> io::Result<Request> {
    let bad = |what: &str| io::Error::new(io::ErrorKind::InvalidData, what.to_string());
    let mut buf = Vec::with_capacity(1024);
    let mut chunk = [0u8; 2048];
    let head_end = loop {
        if let Some(at) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            break at;
        }
        if buf.len() > MOST_HEAD {
            return Err(bad("headers too long"));
        }
        let n = stream.read(&mut chunk)?;
        if n == 0 {
            return Err(bad("closed early"));
        }
        buf.extend_from_slice(&chunk[..n]);
    };
    if head_end > MOST_HEAD {
        return Err(bad("headers too long"));
    }
    let head = std::str::from_utf8(&buf[..head_end]).map_err(|_| bad("headers are not text"))?;
    let mut lines = head.split("\r\n");
    let mut first = lines.next().unwrap_or_default().split(' ');
    let (method, path, version) = (first.next(), first.next(), first.next());
    let (Some(method), Some(path), Some(version)) = (method, path, version) else {
        return Err(bad("no request line"));
    };
    if !version.starts_with("HTTP/1.") {
        return Err(bad("not HTTP/1"));
    }
    let mut headers = Vec::new();
    for line in lines {
        let (k, v) = line.split_once(':').ok_or_else(|| bad("broken header"))?;
        headers.push((k.trim().to_string(), v.trim().to_string()));
    }
    let request = Request { method: method.to_string(), path: path.to_string(), headers, body: Vec::new() };
    if request.header("transfer-encoding").is_some() {
        return Err(bad("chunked bodies are not taken"));
    }
    let length = match request.header("content-length") {
        Some(v) => v.parse::<usize>().map_err(|_| bad("bad length"))?,
        None => 0,
    };
    if length > MOST_BODY {
        return Err(bad("body too long"));
    }
    let mut body = buf[head_end + 4..].to_vec();
    body.truncate(length);
    while body.len() < length {
        let n = stream.read(&mut chunk)?;
        if n == 0 {
            return Err(bad("closed early"));
        }
        let room = length - body.len();
        body.extend_from_slice(&chunk[..n.min(room)]);
    }
    Ok(Request { body, ..request })
}

/// Writes a JSON reply and its status line.
pub fn reply(stream: &mut impl Write, status: u16, body: &str) -> io::Result<()> {
    let reason = match status {
        200 => "OK",
        400 => "Bad Request",
        401 => "Unauthorized",
        404 => "Not Found",
        405 => "Method Not Allowed",
        503 => "Service Unavailable",
        _ => "Error",
    };
    let head = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(head.as_bytes())?;
    stream.write_all(body.as_bytes())?;
    stream.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_the_phone_sends() {
        let raw = b"POST /remote/v1/add HTTP/1.1\r\nHost: 192.168.1.24:8201\r\nX-Rustium-Key: abc\r\nContent-Type: application/json\r\nContent-Length: 16\r\nConnection: close\r\n\r\n{\"url\":\"https:\"}";
        let req = read_request(&mut &raw[..]).unwrap();
        assert_eq!(req.method, "POST");
        assert_eq!(req.path, "/remote/v1/add");
        assert_eq!(req.header("x-rustium-key"), Some("abc"));
        assert_eq!(req.body, b"{\"url\":\"https:\"}");
    }

    #[test]
    fn refuses_what_it_does_not_need() {
        let long = format!("GET / HTTP/1.1\r\nX: {}\r\n\r\n", "a".repeat(MOST_HEAD + 10));
        assert!(read_request(&mut long.as_bytes()).is_err());
        let chunked = b"POST / HTTP/1.1\r\nTransfer-Encoding: chunked\r\n\r\n0\r\n\r\n";
        assert!(read_request(&mut &chunked[..]).is_err());
        let big = format!("POST / HTTP/1.1\r\nContent-Length: {}\r\n\r\n", MOST_BODY + 1);
        assert!(read_request(&mut big.as_bytes()).is_err());
        assert!(read_request(&mut &b"GET /\r\n\r\n"[..]).is_err());
    }

    #[test]
    fn writes_a_reply() {
        let mut out = Vec::new();
        reply(&mut out, 401, "{}").unwrap();
        let text = String::from_utf8(out).unwrap();
        assert!(text.starts_with("HTTP/1.1 401 Unauthorized\r\n"));
        assert!(text.ends_with("\r\n\r\n{}"));
    }
}
