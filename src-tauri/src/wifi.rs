use std::collections::HashMap;
use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream, UdpSocket};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::Duration;

pub struct WifiServer {
    port: u16,
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl WifiServer {
    pub fn start(data_dir: PathBuf, port: u16, password: Option<String>) -> Result<Self, String> {
        let listener = TcpListener::bind(("0.0.0.0", port))
            .map_err(|e| format!("Could not start WiFi transfer on port {port}: {e}"))?;
        listener.set_nonblocking(true).map_err(|e| e.to_string())?;
        let stop = Arc::new(AtomicBool::new(false));
        let stop_thread = stop.clone();
        let handle = thread::spawn(move || {
            while !stop_thread.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((stream, _addr)) => {
                        let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                        if let Err(err) = handle_connection(stream, &data_dir, password.as_deref()) {
                            crate::logger::error(&format!("WiFi transfer request failed: {err}"));
                        }
                    }
                    Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(40));
                    }
                    Err(_) => break,
                }
            }
        });
        Ok(Self {
            port,
            stop,
            handle: Some(handle),
        })
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    pub fn stop(mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for WifiServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

pub fn local_ip() -> String {
    if let Ok(socket) = UdpSocket::bind("0.0.0.0:0") {
        if socket.connect("8.8.8.8:80").is_ok() {
            if let Ok(addr) = socket.local_addr() {
                let ip = addr.ip();
                if !ip.is_loopback() {
                    return ip.to_string();
                }
            }
        }
    }
    "127.0.0.1".to_string()
}

fn handle_connection(
    mut stream: TcpStream,
    data_dir: &Path,
    password: Option<&str>,
) -> std::io::Result<()> {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 1024];
    loop {
        match stream.read(&mut tmp) {
            Ok(0) => break,
            Ok(n) => {
                buf.extend_from_slice(&tmp[..n]);
                if buf.windows(4).any(|w| w == b"\r\n\r\n") || buf.len() > 16384 {
                    break;
                }
            }
            Err(_) => break,
        }
    }
    let req = String::from_utf8_lossy(&buf);
    let line = req.lines().next().unwrap_or("");
    let mut parts = line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let target = parts.next().unwrap_or("/");
    if method != "GET" {
        return write_response(
            &mut stream,
            "405 Method Not Allowed",
            "text/plain; charset=utf-8",
            b"Method not allowed",
            &[],
        );
    }
    let (path, query) = match target.split_once('?') {
        Some((p, q)) => (p, q),
        None => (target, ""),
    };
    let params = parse_query(query);
    let expected = password.filter(|p| !p.is_empty());
    if let Some(expected) = expected {
        let provided = params.get("pw").map(|s| s.as_str());
        if provided != Some(expected) {
            let html = login_page(provided.is_some());
            return write_response(
                &mut stream,
                "200 OK",
                "text/html; charset=utf-8",
                html.as_bytes(),
                &[],
            );
        }
    }
    let pw_suffix = match expected {
        Some(p) => format!("&amp;pw={}", percent_encode(p)),
        None => String::new(),
    };
    match path {
        "/" | "/index.html" => {
            let html = file_list_page(data_dir, &pw_suffix);
            write_response(
                &mut stream,
                "200 OK",
                "text/html; charset=utf-8",
                html.as_bytes(),
                &[],
            )
        }
        "/file" => {
            let kind = params.get("kind").cloned().unwrap_or_default();
            let name = params.get("name").cloned().unwrap_or_default();
            match safe_file_path(data_dir, &kind, &name) {
                Some(file_path) if file_path.is_file() => match fs::read(&file_path) {
                    Ok(bytes) => {
                        let content_type = content_type_for(&name);
                        let disposition = format!(
                            "attachment; filename=\"{}\"",
                            name.replace('"', "")
                        );
                        write_response(
                            &mut stream,
                            "200 OK",
                            content_type,
                            &bytes,
                            &[("Content-Disposition", disposition.as_str())],
                        )
                    }
                    Err(_) => write_response(
                        &mut stream,
                        "500 Internal Server Error",
                        "text/plain; charset=utf-8",
                        b"Could not read file",
                        &[],
                    ),
                },
                _ => write_response(
                    &mut stream,
                    "404 Not Found",
                    "text/plain; charset=utf-8",
                    b"File not found",
                    &[],
                ),
            }
        }
        _ => write_response(
            &mut stream,
            "404 Not Found",
            "text/plain; charset=utf-8",
            b"Not found",
            &[],
        ),
    }
}

fn safe_file_path(data_dir: &Path, kind: &str, name: &str) -> Option<PathBuf> {
    let sub = match kind {
        "export" | "exports" => "exports",
        "backup" | "backups" => "backups",
        _ => return None,
    };
    if name.is_empty()
        || name == "."
        || name == ".."
        || name.contains('/')
        || name.contains('\\')
        || name.contains("..")
    {
        return None;
    }
    Some(data_dir.join(sub).join(name))
}

fn content_type_for(name: &str) -> &'static str {
    let lower = name.to_lowercase();
    if lower.ends_with(".csv") {
        "text/csv; charset=utf-8"
    } else if lower.ends_with(".html") || lower.ends_with(".htm") {
        "text/html; charset=utf-8"
    } else if lower.ends_with(".pdf") {
        "application/pdf"
    } else if lower.ends_with(".db") {
        "application/octet-stream"
    } else {
        "application/octet-stream"
    }
}

fn write_response(
    stream: &mut TcpStream,
    status: &str,
    content_type: &str,
    body: &[u8],
    extra_headers: &[(&str, &str)],
) -> std::io::Result<()> {
    let mut head = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n",
        body.len()
    );
    for (key, value) in extra_headers {
        head.push_str(&format!("{key}: {value}\r\n"));
    }
    head.push_str("\r\n");
    stream.write_all(head.as_bytes())?;
    stream.write_all(body)?;
    stream.flush()
}

fn escape_html(s: &str) -> String {
    s.split('&')
        .collect::<Vec<_>>()
        .join("&amp;")
        .split('<')
        .collect::<Vec<_>>()
        .join("&lt;")
        .split('>')
        .collect::<Vec<_>>()
        .join("&gt;")
        .split('"')
        .collect::<Vec<_>>()
        .join("&quot;")
}

fn login_page(failed: bool) -> String {
    let error = if failed {
        "<p style=\"color:#c0392b\">Wrong password</p>"
    } else {
        ""
    };
    format!(
        "<!DOCTYPE html><html><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>XA3 TimeLog</title><style>body{{font-family:Segoe UI,Arial,sans-serif;margin:24px;}}input{{padding:8px;font-size:16px;width:100%;box-sizing:border-box;margin:8px 0;}}button{{padding:10px 18px;font-size:16px;background:#2f6690;color:#fff;border:none;border-radius:3px;}}</style></head><body><h1>TimeLog</h1><p>This file transfer is password protected.</p>{error}<form method=\"GET\" action=\"/\"><label for=\"pw\">Password</label><input id=\"pw\" type=\"password\" name=\"pw\" autofocus><button type=\"submit\">Open</button></form></body></html>"
    )
}

fn list_dir_files(dir: &Path) -> Vec<(String, u64)> {
    let mut out = Vec::new();
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
                let name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or_default()
                    .to_string();
                let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
                out.push((name, size));
            }
        }
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

fn file_list_page(data_dir: &Path, pw_suffix: &str) -> String {
    let mut html = String::from(
        "<!DOCTYPE html><html><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>TimeLog files</title><style>body{font-family:Segoe UI,Arial,sans-serif;margin:20px;color:#222;}h1{font-size:20px;}h2{font-size:16px;margin-top:20px;}a{display:block;padding:8px 0;border-bottom:1px solid #ddd;color:#2f6690;text-decoration:none;}small{color:#777;}</style></head><body><h1>TimeLog files</h1>",
    );
    for (kind, title, subdir) in [
        ("export", "Exports", "exports"),
        ("backup", "Backups", "backups"),
    ] {
        let files = list_dir_files(&data_dir.join(subdir));
        html.push_str(&format!("<h2>{title}</h2>"));
        if files.is_empty() {
            html.push_str("<p>No files</p>");
        }
        for (name, size) in files {
            let href = format!(
                "/file?kind={}&amp;name={}{}",
                kind,
                percent_encode(&name),
                pw_suffix
            );
            html.push_str(&format!(
                "<a href=\"{}\">{} <small>({} bytes)</small></a>",
                escape_html(&href),
                escape_html(&name),
                size
            ));
        }
    }
    html.push_str("</body></html>");
    html
}

fn percent_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        let c = b as char;
        if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '~') {
            out.push(c);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

pub(crate) fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'%' if i + 2 < bytes.len() => {
                if let (Some(hi), Some(lo)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                    out.push(hi * 16 + lo);
                    i += 3;
                } else {
                    out.push(bytes[i]);
                    i += 1;
                }
            }
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).to_string()
}

pub(crate) fn parse_query(q: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for part in q.split('&') {
        if part.is_empty() {
            continue;
        }
        let (k, v) = part.split_once('=').unwrap_or((part, ""));
        map.insert(percent_decode(k), percent_decode(v));
    }
    map
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir() -> PathBuf {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("timelog-wifi-test-{}-{}", std::process::id(), stamp));
        fs::create_dir_all(dir.join("exports")).unwrap();
        fs::write(dir.join("exports").join("test.csv"), "a,b\n1,2\n").unwrap();
        dir
    }

    #[test]
    fn serves_files_and_password() {
        let dir = temp_dir();
        let port = {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            listener.local_addr().unwrap().port()
        };
        let server = WifiServer::start(dir.clone(), port, None).unwrap();

        let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
        stream
            .write_all(b"GET /file?kind=export&name=test.csv HTTP/1.1\r\nHost: localhost\r\n\r\n")
            .unwrap();
        let mut resp = String::new();
        stream.read_to_string(&mut resp).unwrap();
        assert!(resp.contains("200 OK"));
        assert!(resp.contains("a,b"));
        assert!(resp.contains("text/csv"));

        let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
        stream
            .write_all(b"GET / HTTP/1.1\r\nHost: localhost\r\n\r\n")
            .unwrap();
        let mut resp = String::new();
        stream.read_to_string(&mut resp).unwrap();
        assert!(resp.contains("test.csv"));

        server.stop();

        let server = WifiServer::start(dir.clone(), port, Some("secret".to_string())).unwrap();
        let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
        stream
            .write_all(b"GET / HTTP/1.1\r\nHost: localhost\r\n\r\n")
            .unwrap();
        let mut resp = String::new();
        stream.read_to_string(&mut resp).unwrap();
        assert!(resp.contains("type=\"password\""));
        assert!(!resp.contains("test.csv"));

        let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
        stream
            .write_all(b"GET /?pw=secret HTTP/1.1\r\nHost: localhost\r\n\r\n")
            .unwrap();
        let mut resp = String::new();
        stream.read_to_string(&mut resp).unwrap();
        assert!(resp.contains("test.csv"));
        assert!(resp.contains("pw=secret"));

        let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
        stream
            .write_all(b"GET /file?kind=export&name=..%5Cevil HTTP/1.1\r\nHost: localhost\r\n\r\n")
            .unwrap();
        let mut resp = String::new();
        stream.read_to_string(&mut resp).unwrap();
        assert!(resp.contains("200 OK"));
        assert!(resp.contains("password"));

        server.stop();
        fs::remove_dir_all(dir).ok();
    }
}
