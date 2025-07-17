//! Capstone 3: Multi-threaded HTTP/1.1 Server with Request Parser, Router & Graceful Shutdown.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::Duration;

#[derive(Debug, PartialEq, Eq)]
pub struct HttpRequest {
    pub method: String,
    pub path: String,
    pub headers: HashMap<String, String>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct HttpResponse {
    pub status_code: u16,
    pub reason: &'static str,
    pub content_type: &'static str,
    pub body: String,
}

impl HttpResponse {
    pub fn ok_json(body: impl Into<String>) -> Self {
        Self {
            status_code: 200,
            reason: "OK",
            content_type: "application/json",
            body: body.into(),
        }
    }

    pub fn not_found(path: &str) -> Self {
        Self {
            status_code: 404,
            reason: "Not Found",
            content_type: "text/plain; charset=utf-8",
            body: format!("404 Not Found: {path}"),
        }
    }

    pub fn bad_request() -> Self {
        Self {
            status_code: 400,
            reason: "Bad Request",
            content_type: "text/plain; charset=utf-8",
            body: String::from("400 Bad Request"),
        }
    }

    pub fn to_wire(&self) -> String {
        format!(
            "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            self.status_code,
            self.reason,
            self.content_type,
            self.body.len(),
            self.body
        )
    }
}

pub fn parse_http_request<R: BufRead>(reader: &mut R) -> Option<HttpRequest> {
    let mut reader = reader.take(8 * 1024);
    let mut request_line = String::new();
    if reader.read_line(&mut request_line).ok()? == 0 {
        return None;
    }
    let mut parts = request_line.split_whitespace();
    let method = parts.next()?.to_string();
    let path = parts.next()?.to_string();
    let version = parts.next()?;
    if !matches!(version, "HTTP/1.0" | "HTTP/1.1") || parts.next().is_some() {
        return None;
    }

    let mut headers = HashMap::new();
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).ok()? == 0 {
            return None;
        }
        let trimmed = line.trim_end_matches(['\r', '\n']);
        if trimmed.is_empty() {
            break;
        }
        if let Some((k, v)) = trimmed.split_once(':') {
            headers.insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
        }
    }
    Some(HttpRequest {
        method,
        path,
        headers,
    })
}

pub fn route_request(req: &HttpRequest) -> HttpResponse {
    match (req.method.as_str(), req.path.as_str()) {
        ("GET", "/health") => HttpResponse::ok_json(r#"{"status":"ok"}"#),
        ("GET", path) if path.starts_with("/echo/") => {
            let msg = &path["/echo/".len()..];
            let escaped = json_escape(msg);
            HttpResponse::ok_json(format!(r#"{{"echo":"{escaped}"}}"#))
        }
        _ => HttpResponse::not_found(&req.path),
    }
}

fn json_escape(input: &str) -> String {
    let mut encoded = String::new();
    for ch in input.chars() {
        match ch {
            '"' => encoded.push_str("\\\""),
            '\\' => encoded.push_str("\\\\"),
            ch if ch <= '\u{1f}' => {
                use std::fmt::Write as _;
                write!(&mut encoded, "\\u{:04x}", u32::from(ch)).expect("writing into a String");
            }
            ch => encoded.push(ch),
        }
    }
    encoded
}

fn handle_connection(mut stream: TcpStream) {
    let timeout = Some(Duration::from_secs(2));
    if stream.set_read_timeout(timeout).is_err() || stream.set_write_timeout(timeout).is_err() {
        return;
    }
    let mut reader = BufReader::new(&stream);
    let resp = match parse_http_request(&mut reader) {
        Some(req) => route_request(&req),
        None => HttpResponse::bad_request(),
    };
    let _ = stream.write_all(resp.to_wire().as_bytes());
    let _ = stream.flush();
}

/// Starts a multi-threaded HTTP/1.1 server bound to `addr`, returning the bound `SocketAddr`,
/// a shutdown flag, and the acceptor `JoinHandle`.
pub fn start_server(
    addr: &str,
    workers: usize,
) -> std::io::Result<(SocketAddr, Arc<AtomicBool>, thread::JoinHandle<()>)> {
    let listener = TcpListener::bind(addr)?;
    let local_addr = listener.local_addr()?;
    listener.set_nonblocking(true)?;

    let shutdown = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&shutdown);
    let worker_count = workers.max(1);

    let handle = thread::spawn(move || {
        let (tx, rx) = mpsc::channel::<TcpStream>();
        let shared_rx = Arc::new(Mutex::new(rx));
        let mut pool = Vec::with_capacity(worker_count);

        for _ in 0..worker_count {
            let rx_ref = Arc::clone(&shared_rx);
            pool.push(thread::spawn(move || loop {
                let conn = rx_ref.lock().unwrap().recv();
                match conn {
                    Ok(stream) => handle_connection(stream),
                    Err(_) => break,
                }
            }));
        }

        while !flag.load(Ordering::Acquire) {
            match listener.accept() {
                Ok((stream, _)) => {
                    let _ = stream.set_nonblocking(false);
                    let _ = tx.send(stream);
                }
                Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(5));
                }
                Err(_) => break,
            }
        }

        drop(tx);
        for w in pool {
            let _ = w.join();
        }
    });

    Ok((local_addr, shutdown, handle))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn echo_serializes_quotes_and_backslashes_as_json() {
        let request = HttpRequest {
            method: "GET".into(),
            path: r#"/echo/a"b\c"#.into(),
            headers: HashMap::new(),
        };
        assert_eq!(route_request(&request).body, r#"{"echo":"a\"b\\c"}"#);
    }
    use std::io::Read;

    #[test]
    fn live_server_routes_health_echo_and_404_with_graceful_shutdown() {
        let (addr, shutdown, handle) = start_server("127.0.0.1:0", 2).unwrap();

        let send = |req: &str| -> String {
            let mut stream = TcpStream::connect(addr).unwrap();
            stream.write_all(req.as_bytes()).unwrap();
            let mut resp = String::new();
            stream.read_to_string(&mut resp).unwrap();
            resp
        };

        let r1 = send("GET /health HTTP/1.1\r\nHost: localhost\r\n\r\n");
        assert!(r1.starts_with("HTTP/1.1 200 OK"));
        assert!(r1.contains(r#"{"status":"ok"}"#));

        let r2 = send("GET /echo/rust HTTP/1.1\r\nHost: localhost\r\n\r\n");
        assert!(r2.contains(r#"{"echo":"rust"}"#));

        let r3 = send("GET /missing HTTP/1.1\r\nHost: localhost\r\n\r\n");
        assert!(r3.starts_with("HTTP/1.1 404 Not Found"));

        shutdown.store(true, Ordering::Release);
        handle.join().unwrap();
    }
}
