//! Capstone 4: Concurrent In-Memory Mini-Redis Server with RESP2 Protocol & Lazy TTL Expiration.
//!
//! Supported Commands:
//! - `PING [message]`
//! - `SET key value [EX seconds]`
//! - `GET key`
//! - `DEL key`
//! - `INCR key`
//! - `EXISTS key`

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, RwLock};
use std::thread;
use std::time::{Duration, Instant};

/// Minimal RESP2 frame representation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RespValue {
    SimpleString(String),
    Error(String),
    Integer(i64),
    BulkString(Option<String>),
    Array(Vec<RespValue>),
}

impl RespValue {
    pub fn encode(&self) -> String {
        match self {
            RespValue::SimpleString(s) => format!("+{s}\r\n"),
            RespValue::Error(e) => format!("-ERR {e}\r\n"),
            RespValue::Integer(n) => format!(":{n}\r\n"),
            RespValue::BulkString(Some(s)) => format!("${}\r\n{}\r\n", s.len(), s),
            RespValue::BulkString(None) => String::from("$-1\r\n"),
            RespValue::Array(items) => {
                let mut out = format!("*{}\r\n", items.len());
                for item in items {
                    out.push_str(&item.encode());
                }
                out
            }
        }
    }
}

/// Parses a RESP2 Array of Bulk Strings (`*N\r\n$len\r\n...\r\n`) or inline command line.
pub fn parse_command<R: BufRead>(reader: &mut R) -> std::io::Result<Option<Vec<String>>> {
    let mut line = String::new();
    if reader.read_line(&mut line)? == 0 {
        return Ok(None);
    }
    let trimmed = line.trim_end_matches(['\r', '\n']);
    if trimmed.is_empty() {
        return Ok(Some(Vec::new()));
    }
    if let Some(count_str) = trimmed.strip_prefix('*') {
        let count: usize = count_str
            .parse()
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        if count > 64 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "too many arguments",
            ));
        }
        let mut args = Vec::with_capacity(count);
        for _ in 0..count {
            let mut len_line = String::new();
            reader.read_line(&mut len_line)?;
            let byte_len: usize = len_line
                .trim_end_matches(['\r', '\n'])
                .strip_prefix('$')
                .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidData, "expected $"))?
                .parse()
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
            if byte_len > 1024 * 1024 {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    "bulk string too large",
                ));
            }
            let mut buf = vec![0u8; byte_len];
            reader.read_exact(&mut buf)?;
            let mut crlf = [0u8; 2];
            reader.read_exact(&mut crlf)?;
            if crlf != *b"\r\n" {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    "expected CRLF",
                ));
            }
            let s = String::from_utf8(buf)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
            args.push(s);
        }
        Ok(Some(args))
    } else {
        Ok(Some(
            trimmed.split_whitespace().map(str::to_string).collect(),
        ))
    }
}

struct Entry {
    value: String,
    expires_at: Option<Instant>,
}

impl Entry {
    fn is_expired(&self, now: Instant) -> bool {
        self.expires_at.is_some_and(|exp| now >= exp)
    }
}

#[derive(Clone, Default)]
pub struct MiniRedisStore {
    inner: Arc<RwLock<HashMap<String, Entry>>>,
}

impl MiniRedisStore {
    pub fn execute(&self, args: &[String]) -> RespValue {
        let Some(cmd) = args.first() else {
            return RespValue::Error("empty command".into());
        };
        match cmd.to_ascii_uppercase().as_str() {
            "PING" => match args.get(1) {
                Some(msg) => RespValue::BulkString(Some(msg.clone())),
                None => RespValue::SimpleString("PONG".into()),
            },
            "SET" => {
                if !matches!(args.len(), 3 | 5) {
                    return RespValue::Error("usage: SET key value [EX seconds]".into());
                }
                let mut expires_at = None;
                if args.len() >= 5 && args[3].eq_ignore_ascii_case("EX") {
                    match args[4].parse::<u64>() {
                        Ok(secs) => {
                            expires_at = Instant::now().checked_add(Duration::from_secs(secs))
                        }
                        Err(_) => return RespValue::Error("invalid EX seconds".into()),
                    }
                } else if args.len() >= 5 && args[3].eq_ignore_ascii_case("PX") {
                    match args[4].parse::<u64>() {
                        Ok(ms) => {
                            expires_at = Instant::now().checked_add(Duration::from_millis(ms))
                        }
                        Err(_) => return RespValue::Error("invalid PX millis".into()),
                    }
                }
                if args.len() == 5 && expires_at.is_none() {
                    return RespValue::Error("invalid expiration option or duration".into());
                }
                self.inner.write().unwrap().insert(
                    args[1].clone(),
                    Entry {
                        value: args[2].clone(),
                        expires_at,
                    },
                );
                RespValue::SimpleString("OK".into())
            }
            "GET" => {
                if args.len() != 2 {
                    return RespValue::Error("usage: GET key".into());
                }
                let now = Instant::now();
                let expired = {
                    let guard = self.inner.read().unwrap();
                    match guard.get(&args[1]) {
                        Some(entry) if !entry.is_expired(now) => {
                            return RespValue::BulkString(Some(entry.value.clone()));
                        }
                        Some(_) => true,
                        None => false,
                    }
                };
                if expired {
                    let mut guard = self.inner.write().unwrap();
                    if let Some(entry) = guard.get(&args[1]) {
                        if !entry.is_expired(Instant::now()) {
                            return RespValue::BulkString(Some(entry.value.clone()));
                        }
                        guard.remove(&args[1]);
                    }
                }
                RespValue::BulkString(None)
            }
            "DEL" => {
                if args.len() != 2 {
                    return RespValue::Error("usage: DEL key".into());
                }
                let removed = self.inner.write().unwrap().remove(&args[1]).is_some();
                RespValue::Integer(i64::from(removed))
            }
            "EXISTS" => {
                if args.len() != 2 {
                    return RespValue::Error("usage: EXISTS key".into());
                }
                let now = Instant::now();
                let present = self
                    .inner
                    .read()
                    .unwrap()
                    .get(&args[1])
                    .is_some_and(|e| !e.is_expired(now));
                RespValue::Integer(i64::from(present))
            }
            "INCR" => {
                if args.len() != 2 {
                    return RespValue::Error("usage: INCR key".into());
                }
                let now = Instant::now();
                let mut guard = self.inner.write().unwrap();
                let (current, expires_at): (i64, _) = match guard.get(&args[1]) {
                    Some(entry) if !entry.is_expired(now) => match entry.value.parse() {
                        Ok(n) => (n, entry.expires_at),
                        Err(_) => return RespValue::Error("value is not an integer".into()),
                    },
                    _ => (0, None),
                };
                let Some(next) = current.checked_add(1) else {
                    return RespValue::Error("integer overflow".into());
                };
                guard.insert(
                    args[1].clone(),
                    Entry {
                        value: next.to_string(),
                        expires_at,
                    },
                );
                RespValue::Integer(next)
            }
            other => RespValue::Error(format!("unknown command '{other}'")),
        }
    }
}

fn serve_client(mut stream: TcpStream, store: MiniRedisStore) {
    let mut reader = BufReader::new(stream.try_clone().expect("clone tcp stream"));
    while let Ok(Some(args)) = parse_command(&mut reader) {
        if args.is_empty() {
            continue;
        }
        let reply = store.execute(&args);
        if stream.write_all(reply.encode().as_bytes()).is_err() {
            break;
        }
        let _ = stream.flush();
    }
}

pub fn start_mini_redis(
    addr: &str,
) -> std::io::Result<(SocketAddr, Arc<AtomicBool>, thread::JoinHandle<()>)> {
    let listener = TcpListener::bind(addr)?;
    let local_addr = listener.local_addr()?;
    listener.set_nonblocking(true)?;

    let shutdown = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&shutdown);
    let store = MiniRedisStore::default();

    let handle = thread::spawn(move || {
        while !flag.load(Ordering::Acquire) {
            match listener.accept() {
                Ok((stream, _)) => {
                    let _ = stream.set_nonblocking(false);
                    let st = store.clone();
                    thread::spawn(move || serve_client(stream, st));
                }
                Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(5));
                }
                Err(_) => break,
            }
        }
    });

    Ok((local_addr, shutdown, handle))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn store_supports_set_get_incr_del_and_px_ttl_expiration() {
        let store = MiniRedisStore::default();
        let cmd = |parts: &[&str]| -> Vec<String> { parts.iter().map(|s| s.to_string()).collect() };

        assert_eq!(
            store.execute(&cmd(&["PING"])),
            RespValue::SimpleString("PONG".into())
        );
        assert_eq!(
            store.execute(&cmd(&["SET", "lang", "rust"])),
            RespValue::SimpleString("OK".into())
        );
        assert_eq!(
            store.execute(&cmd(&["GET", "lang"])),
            RespValue::BulkString(Some("rust".into()))
        );
        assert_eq!(
            store.execute(&cmd(&["INCR", "hits"])),
            RespValue::Integer(1)
        );
        assert_eq!(
            store.execute(&cmd(&["INCR", "hits"])),
            RespValue::Integer(2)
        );
        assert_eq!(store.execute(&cmd(&["DEL", "lang"])), RespValue::Integer(1));
        assert_eq!(
            store.execute(&cmd(&["EXISTS", "lang"])),
            RespValue::Integer(0)
        );

        // Short millisecond TTL via PX
        store.execute(&cmd(&["SET", "ephemeral", "soon", "PX", "15"]));
        thread::sleep(Duration::from_millis(25));
        assert_eq!(
            store.execute(&cmd(&["GET", "ephemeral"])),
            RespValue::BulkString(None)
        );
    }

    #[test]
    fn failed_increment_leaves_the_original_value() {
        let store = MiniRedisStore::default();
        let cmd = |parts: &[&str]| -> Vec<String> { parts.iter().map(|s| s.to_string()).collect() };
        let max = i64::MAX.to_string();
        store.execute(&cmd(&["SET", "hits", &max]));
        assert!(matches!(
            store.execute(&cmd(&["INCR", "hits"])),
            RespValue::Error(_)
        ));
        assert_eq!(
            store.execute(&cmd(&["GET", "hits"])),
            RespValue::BulkString(Some(max))
        );
    }

    #[test]
    fn live_tcp_resp2_protocol_round_trip() {
        let (addr, shutdown, handle) = start_mini_redis("127.0.0.1:0").unwrap();
        let mut conn = TcpStream::connect(addr).unwrap();
        let mut reader = BufReader::new(conn.try_clone().unwrap());

        let req = RespValue::Array(vec![
            RespValue::BulkString(Some("SET".into())),
            RespValue::BulkString(Some("k1".into())),
            RespValue::BulkString(Some("v1".into())),
        ]);
        conn.write_all(req.encode().as_bytes()).unwrap();
        let mut line = String::new();
        reader.read_line(&mut line).unwrap();
        assert_eq!(line, "+OK\r\n");

        conn.write_all(b"GET k1\r\n").unwrap();
        let mut l1 = String::new();
        let mut l2 = String::new();
        reader.read_line(&mut l1).unwrap();
        reader.read_line(&mut l2).unwrap();
        assert_eq!(l1, "$2\r\n");
        assert_eq!(l2, "v1\r\n");

        drop(conn);
        shutdown.store(true, Ordering::Release);
        handle.join().unwrap();
    }
}
