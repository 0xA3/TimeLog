use crate::db::Storage;
use crate::models::*;
use crate::timer::{self, now_ms, StartOptions, StopBehavior, TimerPatch};
use crate::wifi::{parse_query, percent_decode};
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex, MutexGuard};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter};

pub struct ApiServer {
    port: u16,
    lan: bool,
    cors: bool,
    token: String,
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

struct EventHub {
    subscribers: Mutex<Vec<mpsc::Sender<String>>>,
}

impl EventHub {
    fn new() -> Self {
        Self {
            subscribers: Mutex::new(Vec::new()),
        }
    }

    fn subscribe(&self) -> mpsc::Receiver<String> {
        let (tx, rx) = mpsc::channel();
        if let Ok(mut subs) = self.subscribers.lock() {
            subs.push(tx);
        }
        rx
    }

    fn publish(&self, message: &str) {
        if let Ok(mut subs) = self.subscribers.lock() {
            subs.retain(|tx| tx.send(message.to_string()).is_ok());
        }
    }
}

struct ApiInner {
    storage: Arc<Mutex<Storage>>,
    token: String,
    cors: bool,
    app: Option<AppHandle>,
    stop: Arc<AtomicBool>,
    hub: EventHub,
}

pub fn generate_token() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let pid = std::process::id() as u128;
    let stack_addr = (&nanos as *const u128) as usize as u128;
    let mut out = String::new();
    for seed in [
        0x9e3779b97f4a7c15u64,
        0xc2b2ae3d27d4eb4fu64,
        0x165667b19e3779f9u64,
        0x85ebca77c2b2ae63u64,
    ] {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        seed.hash(&mut hasher);
        nanos.hash(&mut hasher);
        pid.hash(&mut hasher);
        stack_addr.hash(&mut hasher);
        out.push_str(&format!("{:016x}", hasher.finish()));
    }
    out
}

pub fn api_url(port: u16, lan: bool) -> String {
    if lan {
        format!("http://{}:{}", crate::wifi::local_ip(), port)
    } else {
        format!("http://127.0.0.1:{}", port)
    }
}

impl ApiServer {
    pub fn start(
        storage: Arc<Mutex<Storage>>,
        port: u16,
        token: String,
        lan: bool,
        cors: bool,
        app: Option<AppHandle>,
    ) -> Result<Self, String> {
        let token = token.trim().to_string();
        if token.is_empty() {
            return Err("API token must not be empty".to_string());
        }
        let address = if lan { ("0.0.0.0", port) } else { ("127.0.0.1", port) };
        let listener = TcpListener::bind(address)
            .map_err(|e| format!("Could not start API on port {port}: {e}"))?;
        listener.set_nonblocking(true).map_err(|e| e.to_string())?;
        let stop = Arc::new(AtomicBool::new(false));
        let inner = Arc::new(ApiInner {
            storage,
            token: token.clone(),
            cors,
            app,
            stop: stop.clone(),
            hub: EventHub::new(),
        });
        let accept_stop = stop.clone();
        let handle = thread::spawn(move || {
            while !accept_stop.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((stream, _addr)) => {
                        let conn_inner = inner.clone();
                        thread::spawn(move || {
                            if let Err(err) = handle_connection(stream, conn_inner) {
                                crate::logger::error(&format!("API request failed: {err}"));
                            }
                        });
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
            lan,
            cors,
            token,
            stop,
            handle: Some(handle),
        })
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    pub fn lan(&self) -> bool {
        self.lan
    }

    pub fn cors(&self) -> bool {
        self.cors
    }

    pub fn token(&self) -> &str {
        &self.token
    }

    pub fn stop(mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for ApiServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

struct Request {
    method: String,
    path: String,
    query: HashMap<String, String>,
    headers: HashMap<String, String>,
    body: Vec<u8>,
}

struct Response {
    status: u16,
    content_type: String,
    body: Vec<u8>,
    headers: Vec<(String, String)>,
}

impl Response {
    fn json<T: Serialize>(status: u16, value: &T) -> Self {
        let body = serde_json::to_vec(value).unwrap_or_else(|_| b"null".to_vec());
        Self {
            status,
            content_type: "application/json; charset=utf-8".to_string(),
            body,
            headers: Vec::new(),
        }
    }

    fn error(status: u16, message: impl Into<String>) -> Self {
        Self::json(status, &json!({ "error": message.into() }))
    }

    fn empty(status: u16) -> Self {
        Self {
            status,
            content_type: "application/json; charset=utf-8".to_string(),
            body: Vec::new(),
            headers: Vec::new(),
        }
    }

    fn bytes(status: u16, content_type: &str, body: Vec<u8>, headers: Vec<(String, String)>) -> Self {
        Self {
            status,
            content_type: content_type.to_string(),
            body,
            headers,
        }
    }
}

fn status_text(status: u16) -> &'static str {
    match status {
        200 => "OK",
        201 => "Created",
        204 => "No Content",
        400 => "Bad Request",
        401 => "Unauthorized",
        404 => "Not Found",
        405 => "Method Not Allowed",
        408 => "Request Timeout",
        409 => "Conflict",
        413 => "Payload Too Large",
        431 => "Request Header Fields Too Large",
        500 => "Internal Server Error",
        _ => "OK",
    }
}

fn find_header_end(buf: &[u8]) -> Option<usize> {
    buf.windows(4).position(|w| w == b"\r\n\r\n")
}

fn read_request(stream: &mut TcpStream) -> Result<Request, Response> {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 4096];
    let header_end;
    loop {
        match stream.read(&mut tmp) {
            Ok(0) => {
                return Err(Response::error(400, "Empty request"));
            }
            Ok(n) => {
                buf.extend_from_slice(&tmp[..n]);
                if let Some(pos) = find_header_end(&buf) {
                    header_end = pos;
                    break;
                }
                if buf.len() > 64 * 1024 {
                    return Err(Response::error(431, "Request headers too large"));
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::TimedOut
                || e.kind() == std::io::ErrorKind::WouldBlock =>
            {
                return Err(Response::error(408, "Request timeout"));
            }
            Err(e) => return Err(Response::error(400, e.to_string())),
        }
    }
    let head = String::from_utf8_lossy(&buf[..header_end]).to_string();
    let mut lines = head.split("\r\n");
    let first = lines.next().unwrap_or("");
    let mut parts = first.split_whitespace();
    let method = parts.next().unwrap_or("").to_uppercase();
    let target = parts.next().unwrap_or("/");
    let mut headers = HashMap::new();
    for line in lines {
        if let Some((key, value)) = line.split_once(':') {
            headers.insert(key.trim().to_lowercase(), value.trim().to_string());
        }
    }
    let content_length = headers
        .get("content-length")
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(0);
    if content_length > 2 * 1024 * 1024 {
        return Err(Response::error(413, "Request body too large"));
    }
    let mut body = buf[header_end + 4..].to_vec();
    while body.len() < content_length {
        match stream.read(&mut tmp) {
            Ok(0) => break,
            Ok(n) => body.extend_from_slice(&tmp[..n]),
            Err(_) => return Err(Response::error(408, "Request body timeout")),
        }
    }
    body.truncate(content_length);
    let (path, query) = match target.split_once('?') {
        Some((p, q)) => (p.to_string(), parse_query(q)),
        None => (target.to_string(), HashMap::new()),
    };
    Ok(Request {
        method,
        path,
        query,
        headers,
        body,
    })
}

fn handle_connection(mut stream: TcpStream, inner: Arc<ApiInner>) -> std::io::Result<()> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));
    let request = match read_request(&mut stream) {
        Ok(req) => req,
        Err(resp) => return write_response(&mut stream, resp, inner.cors),
    };
    if request.method == "OPTIONS" {
        return write_response(&mut stream, Response::empty(204), inner.cors);
    }
    if !is_authorized(&request, &inner.token) {
        let mut resp = Response::error(401, "Unauthorized");
        resp.headers
            .push(("WWW-Authenticate".to_string(), "Bearer".to_string()));
        return write_response(&mut stream, resp, inner.cors);
    }
    if request.method == "GET" && request.path.trim_end_matches('/') == "/api/v1/events" {
        return stream_events(stream, inner);
    }
    let response = match route(&request, &inner) {
        Ok(resp) => resp,
        Err(resp) => resp,
    };
    write_response(&mut stream, response, inner.cors)
}

fn is_authorized(request: &Request, token: &str) -> bool {
    if token.is_empty() {
        return true;
    }
    if let Some(header) = request.headers.get("authorization") {
        let trimmed = header.trim();
        if let Some(prefix) = trimmed.get(..7) {
            if prefix.eq_ignore_ascii_case("bearer ") && trimmed[7..].trim() == token {
                return true;
            }
        }
    }
    if let Some(key) = request.headers.get("x-api-key") {
        if key.trim() == token {
            return true;
        }
    }
    if let Some(query_token) = request.query.get("token") {
        if query_token == token {
            return true;
        }
    }
    false
}

fn write_response(stream: &mut TcpStream, response: Response, cors: bool) -> std::io::Result<()> {
    let mut head = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\n",
        response.status,
        status_text(response.status),
        response.content_type,
        response.body.len()
    );
    for (key, value) in &response.headers {
        head.push_str(&format!("{key}: {value}\r\n"));
    }
    if cors {
        head.push_str("Access-Control-Allow-Origin: *\r\n");
        head.push_str("Access-Control-Allow-Headers: Authorization, Content-Type, X-API-Key\r\n");
        head.push_str("Access-Control-Allow-Methods: GET, POST, PUT, PATCH, DELETE, OPTIONS\r\n");
    }
    head.push_str("\r\n");
    stream.write_all(head.as_bytes())?;
    if !response.body.is_empty() {
        stream.write_all(&response.body)?;
    }
    stream.flush()
}

fn stream_events(mut stream: TcpStream, inner: Arc<ApiInner>) -> std::io::Result<()> {
    let rx = inner.hub.subscribe();
    let mut head = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-cache\r\nConnection: keep-alive\r\n".to_string();
    if inner.cors {
        head.push_str("Access-Control-Allow-Origin: *\r\n");
        head.push_str("Access-Control-Allow-Headers: Authorization, Content-Type, X-API-Key\r\n");
    }
    head.push_str("\r\n");
    stream.write_all(head.as_bytes())?;
    stream.write_all(b"event: ready\ndata: {}\n\n")?;
    stream.flush()?;
    let mut last_ping = Instant::now();
    loop {
        if inner.stop.load(Ordering::Relaxed) {
            break;
        }
        match rx.recv_timeout(Duration::from_millis(500)) {
            Ok(message) => {
                stream.write_all(format!("data: {message}\n\n").as_bytes())?;
                stream.flush()?;
                last_ping = Instant::now();
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {
                if last_ping.elapsed() >= Duration::from_secs(15) {
                    stream.write_all(b": ping\n\n")?;
                    stream.flush()?;
                    last_ping = Instant::now();
                }
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }
    Ok(())
}

fn lock_storage(inner: &ApiInner) -> Result<MutexGuard<'_, Storage>, Response> {
    inner
        .storage
        .lock()
        .map_err(|_| Response::error(500, "Database lock poisoned"))
}

fn storage_error(err: String) -> Response {
    let lower = err.to_lowercase();
    let status = if lower.contains("not found") {
        404
    } else if lower.contains("already")
        || lower.contains("is paused")
        || lower.contains("does not belong")
        || lower.contains("not paused")
        || lower.contains("active recording")
    {
        409
    } else {
        400
    };
    Response::error(status, err)
}

fn notify(inner: &ApiInner, kind: &str) {
    let payload = json!({ "type": kind });
    let message = payload.to_string();
    inner.hub.publish(&message);
    if let Some(app) = &inner.app {
        let _ = app.emit("api-state-changed", payload);
    }
}

fn parse_value(request: &Request) -> Result<Value, Response> {
    if request.body.is_empty() {
        return Err(Response::error(400, "Request body is required"));
    }
    serde_json::from_slice(&request.body)
        .map_err(|e| Response::error(400, format!("Invalid JSON: {e}")))
}

fn parse_body<T: DeserializeOwned>(request: &Request) -> Result<T, Response> {
    if request.body.is_empty() {
        return Err(Response::error(400, "Request body is required"));
    }
    serde_json::from_slice(&request.body)
        .map_err(|e| Response::error(400, format!("Invalid JSON: {e}")))
}

fn parse_body_default<T: DeserializeOwned + Default>(request: &Request) -> Result<T, Response> {
    if request.body.is_empty() {
        return Ok(T::default());
    }
    serde_json::from_slice(&request.body)
        .map_err(|e| Response::error(400, format!("Invalid JSON: {e}")))
}

fn parse_id(segment: &str, kind: &str) -> Result<i64, Response> {
    segment
        .parse::<i64>()
        .map_err(|_| Response::error(400, format!("Invalid {kind} id: {segment}")))
}

fn query_opt_i64(query: &HashMap<String, String>, key: &str) -> Result<Option<i64>, Response> {
    match query.get(key) {
        None => Ok(None),
        Some(value) if value.trim().is_empty() => Ok(None),
        Some(value) => value
            .trim()
            .parse::<i64>()
            .map(Some)
            .map_err(|_| Response::error(400, format!("Invalid integer for {key}"))),
    }
}

fn query_bool(query: &HashMap<String, String>, key: &str) -> Result<Option<bool>, Response> {
    match query.get(key) {
        None => Ok(None),
        Some(value) => match value.trim().to_lowercase().as_str() {
            "true" | "1" | "yes" => Ok(Some(true)),
            "false" | "0" | "no" => Ok(Some(false)),
            _ => Err(Response::error(400, format!("Invalid boolean for {key}"))),
        },
    }
}

fn route(request: &Request, inner: &ApiInner) -> Result<Response, Response> {
    let trimmed = request.path.trim_matches('/');
    let segments: Vec<String> = if trimmed.is_empty() {
        Vec::new()
    } else {
        trimmed.split('/').map(percent_decode).collect()
    };
    if request.path == "/openapi.json"
        || (segments.len() == 3
            && segments[0] == "api"
            && segments[1] == "v1"
            && segments[2] == "openapi.json")
    {
        return Ok(Response::json(200, &openapi_doc()));
    }
    if segments.len() < 2 || segments[0] != "api" || segments[1] != "v1" {
        return Err(Response::error(404, "Not found"));
    }
    let rest: Vec<&str> = segments[2..].iter().map(|s| s.as_str()).collect();
    let method = request.method.as_str();
    match (method, rest.as_slice()) {
        ("GET", []) => Ok(Response::json(
            200,
            &json!({
                "name": "XA3 TimeLog API",
                "version": env!("CARGO_PKG_VERSION"),
                "openapi": "/api/v1/openapi.json"
            }),
        )),
        ("GET", ["status"]) => {
            let guard = lock_storage(inner)?;
            let timer = guard.get_active_timer().map_err(storage_error)?;
            let selection = guard.get_selection().map_err(storage_error)?;
            drop(guard);
            Ok(Response::json(
                200,
                &json!({
                    "version": env!("CARGO_PKG_VERSION"),
                    "timer": timer,
                    "selection": selection
                }),
            ))
        }
        ("GET", ["selection"]) => {
            let guard = lock_storage(inner)?;
            let selection = guard.get_selection().map_err(storage_error)?;
            Ok(Response::json(200, &selection))
        }
        ("PUT", ["selection"]) => {
            let selection: Selection = parse_body(request)?;
            let saved = {
                let guard = lock_storage(inner)?;
                guard.validate_selection(&selection).map_err(storage_error)?;
                if let Some(active) = guard.get_active_timer().map_err(storage_error)? {
                    if let Some(client_id) = selection.client_id {
                        if client_id != active.client_id {
                            return Err(Response::error(
                                409,
                                "Client cannot be changed while a recording is active",
                            ));
                        }
                    }
                    if let Some(project_id) = selection.project_id {
                        if project_id != active.project_id {
                            return Err(Response::error(
                                409,
                                "Project cannot be changed while a recording is active",
                            ));
                        }
                    }
                    if let Some(activity_id) = selection.activity_id {
                        if activity_id != active.activity_id {
                            timer::patch(
                                &guard,
                                TimerPatch {
                                    activity_id: Some(activity_id),
                                    ..Default::default()
                                },
                            )
                            .map_err(storage_error)?;
                        }
                    }
                }
                guard.save_selection(selection).map_err(storage_error)?
            };
            notify(inner, "selection");
            Ok(Response::json(200, &saved))
        }
        ("GET", ["timer"]) => {
            let guard = lock_storage(inner)?;
            let timer = guard.get_active_timer().map_err(storage_error)?;
            Ok(Response::json(200, &timer))
        }
        ("POST", ["timer", "start"]) => {
            let options: StartOptions = parse_body_default(request)?;
            let started = {
                let guard = lock_storage(inner)?;
                timer::start(&guard, options).map_err(storage_error)?
            };
            notify(inner, "timer");
            Ok(Response::json(201, &started))
        }
        ("POST", ["timer", "pause"]) => {
            let paused = {
                let guard = lock_storage(inner)?;
                timer::pause(&guard).map_err(storage_error)?
            };
            notify(inner, "timer");
            Ok(Response::json(200, &paused))
        }
        ("POST", ["timer", "continue"]) => {
            let resumed = {
                let guard = lock_storage(inner)?;
                timer::continue_timer(&guard).map_err(storage_error)?
            };
            notify(inner, "timer");
            Ok(Response::json(200, &resumed))
        }
        ("POST", ["timer", "stop"]) => {
            #[derive(Default, serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct StopRequest {
                end_ms: Option<i64>,
                behavior: Option<String>,
            }
            let body: StopRequest = parse_body_default(request)?;
            let behavior = StopBehavior::parse(body.behavior.as_deref()).map_err(|e| Response::error(400, e))?;
            let outcome = {
                let guard = lock_storage(inner)?;
                timer::stop(&guard, behavior, body.end_ms).map_err(storage_error)?
            };
            notify(inner, "timer");
            Ok(Response::json(200, &outcome))
        }
        ("PATCH", ["timer"]) => {
            let patch: TimerPatch = parse_body(request)?;
            let updated = {
                let guard = lock_storage(inner)?;
                timer::patch(&guard, patch).map_err(storage_error)?
            };
            notify(inner, "timer");
            Ok(Response::json(200, &updated))
        }
        ("GET", ["clients"]) => {
            let include_archived = query_bool(&request.query, "includeArchived")?.unwrap_or(false);
            let guard = lock_storage(inner)?;
            let clients = guard.list_clients(include_archived).map_err(storage_error)?;
            Ok(Response::json(200, &clients))
        }
        ("POST", ["clients"]) => {
            let mut input: ClientInput = parse_body(request)?;
            input.id = None;
            let client = {
                let guard = lock_storage(inner)?;
                guard.save_client(input).map_err(storage_error)?
            };
            notify(inner, "clients");
            Ok(Response::json(201, &client))
        }
        ("GET", ["clients", id]) => {
            let id = parse_id(id, "client")?;
            let guard = lock_storage(inner)?;
            let client = guard.get_client(id).map_err(storage_error)?;
            Ok(Response::json(200, &client))
        }
        ("PUT", ["clients", id]) => {
            let id = parse_id(id, "client")?;
            let mut input: ClientInput = parse_body(request)?;
            input.id = Some(id);
            let client = {
                let guard = lock_storage(inner)?;
                guard.save_client(input).map_err(storage_error)?
            };
            notify(inner, "clients");
            Ok(Response::json(200, &client))
        }
        ("PATCH", ["clients", id]) => {
            let id = parse_id(id, "client")?;
            let value = parse_value(request)?;
            let obj = value.as_object().ok_or_else(|| Response::error(400, "Expected a JSON object"))?;
            let client = {
                let guard = lock_storage(inner)?;
                if let Some(name) = obj.get("name") {
                    let name = name.as_str().ok_or_else(|| Response::error(400, "name must be a string"))?;
                    guard
                        .save_client(ClientInput {
                            id: Some(id),
                            name: name.to_string(),
                        })
                        .map_err(storage_error)?;
                }
                if let Some(archived) = obj.get("archived") {
                    let archived = archived
                        .as_bool()
                        .ok_or_else(|| Response::error(400, "archived must be a boolean"))?;
                    guard.set_client_archived(id, archived).map_err(storage_error)?;
                }
                guard.get_client(id).map_err(storage_error)?
            };
            notify(inner, "clients");
            Ok(Response::json(200, &client))
        }
        ("DELETE", ["clients", id]) => {
            let id = parse_id(id, "client")?;
            {
                let guard = lock_storage(inner)?;
                if let Some(active) = guard.get_active_timer().map_err(storage_error)? {
                    if active.client_id == id {
                        return Err(Response::error(409, "Client is used by the active recording"));
                    }
                }
                guard.delete_client(id).map_err(storage_error)?;
            }
            notify(inner, "clients");
            Ok(Response::empty(204))
        }
        ("GET", ["projects"]) => {
            let include_archived = query_bool(&request.query, "includeArchived")?.unwrap_or(false);
            let client_id = query_opt_i64(&request.query, "clientId")?;
            let guard = lock_storage(inner)?;
            let projects = match client_id {
                Some(cid) => guard.list_projects(cid, include_archived).map_err(storage_error)?,
                None => guard.list_all_projects(include_archived).map_err(storage_error)?,
            };
            Ok(Response::json(200, &projects))
        }
        ("POST", ["projects"]) => {
            let mut input: ProjectInput = parse_body(request)?;
            input.id = None;
            let project = {
                let guard = lock_storage(inner)?;
                guard.save_project(input).map_err(storage_error)?
            };
            notify(inner, "projects");
            Ok(Response::json(201, &project))
        }
        ("GET", ["projects", id]) => {
            let id = parse_id(id, "project")?;
            let guard = lock_storage(inner)?;
            let project = guard.get_project(id).map_err(storage_error)?;
            Ok(Response::json(200, &project))
        }
        ("PUT", ["projects", id]) => {
            let id = parse_id(id, "project")?;
            let mut input: ProjectInput = parse_body(request)?;
            input.id = Some(id);
            let project = {
                let guard = lock_storage(inner)?;
                guard.save_project(input).map_err(storage_error)?
            };
            notify(inner, "projects");
            Ok(Response::json(200, &project))
        }
        ("PATCH", ["projects", id]) => {
            let id = parse_id(id, "project")?;
            let value = parse_value(request)?;
            let obj = value.as_object().ok_or_else(|| Response::error(400, "Expected a JSON object"))?;
            let project = {
                let guard = lock_storage(inner)?;
                let mut current = guard.get_project(id).map_err(storage_error)?;
                let mut changed_fields = false;
                if let Some(client_id) = obj.get("clientId") {
                    current.client_id = client_id
                        .as_i64()
                        .ok_or_else(|| Response::error(400, "clientId must be an integer"))?;
                    changed_fields = true;
                }
                if let Some(name) = obj.get("name") {
                    current.name = name
                        .as_str()
                        .ok_or_else(|| Response::error(400, "name must be a string"))?
                        .to_string();
                    changed_fields = true;
                }
                if let Some(rate) = obj.get("hourlyRateCents") {
                    current.hourly_rate_cents = if rate.is_null() {
                        None
                    } else {
                        Some(
                            rate.as_i64()
                                .ok_or_else(|| Response::error(400, "hourlyRateCents must be an integer or null"))?,
                        )
                    };
                    changed_fields = true;
                }
                if changed_fields {
                    guard
                        .save_project(ProjectInput {
                            id: Some(id),
                            client_id: current.client_id,
                            name: current.name,
                            hourly_rate_cents: current.hourly_rate_cents,
                        })
                        .map_err(storage_error)?;
                }
                if let Some(archived) = obj.get("archived") {
                    let archived = archived
                        .as_bool()
                        .ok_or_else(|| Response::error(400, "archived must be a boolean"))?;
                    guard.set_project_archived(id, archived).map_err(storage_error)?;
                }
                guard.get_project(id).map_err(storage_error)?
            };
            notify(inner, "projects");
            Ok(Response::json(200, &project))
        }
        ("DELETE", ["projects", id]) => {
            let id = parse_id(id, "project")?;
            {
                let guard = lock_storage(inner)?;
                if let Some(active) = guard.get_active_timer().map_err(storage_error)? {
                    if active.project_id == id {
                        return Err(Response::error(409, "Project is used by the active recording"));
                    }
                }
                guard.delete_project(id).map_err(storage_error)?;
            }
            notify(inner, "projects");
            Ok(Response::empty(204))
        }
        ("GET", ["projects", id, "activities"]) => {
            let id = parse_id(id, "project")?;
            let guard = lock_storage(inner)?;
            let activities = guard.list_activities(id).map_err(storage_error)?;
            Ok(Response::json(200, &activities))
        }
        ("POST", ["projects", project_id, "activities", activity_id]) => {
            let project_id = parse_id(project_id, "project")?;
            let activity_id = parse_id(activity_id, "activity")?;
            let activity = {
                let guard = lock_storage(inner)?;
                guard
                    .add_project_activity(project_id, activity_id)
                    .map_err(storage_error)?
            };
            notify(inner, "activities");
            Ok(Response::json(200, &activity))
        }
        ("DELETE", ["projects", project_id, "activities", activity_id]) => {
            let project_id = parse_id(project_id, "project")?;
            let activity_id = parse_id(activity_id, "activity")?;
            {
                let guard = lock_storage(inner)?;
                if let Some(active) = guard.get_active_timer().map_err(storage_error)? {
                    if active.project_id == project_id
                        && (active.activity_id == activity_id
                            || active.paused_activity_id == Some(activity_id))
                    {
                        return Err(Response::error(
                            409,
                            "Activity is used by the active recording",
                        ));
                    }
                }
                guard
                    .delete_activity(project_id, activity_id)
                    .map_err(storage_error)?;
            }
            notify(inner, "activities");
            Ok(Response::empty(204))
        }
        ("GET", ["activities"]) => {
            let project_id = query_opt_i64(&request.query, "projectId")?;
            let guard = lock_storage(inner)?;
            let activities = match project_id {
                Some(pid) => guard.list_activities(pid).map_err(storage_error)?,
                None => guard.list_all_activities().map_err(storage_error)?,
            };
            Ok(Response::json(200, &activities))
        }
        ("POST", ["activities"]) => {
            let mut input: ActivityInput = parse_body(request)?;
            input.id = None;
            let activity = {
                let guard = lock_storage(inner)?;
                guard.save_activity(input).map_err(storage_error)?
            };
            notify(inner, "activities");
            Ok(Response::json(201, &activity))
        }
        ("GET", ["activities", id]) => {
            let id = parse_id(id, "activity")?;
            let guard = lock_storage(inner)?;
            let activity = guard.get_activity(id).map_err(storage_error)?;
            Ok(Response::json(200, &activity))
        }
        ("PUT", ["activities", id]) | ("PATCH", ["activities", id]) => {
            let id = parse_id(id, "activity")?;
            let value = parse_value(request)?;
            let name = value
                .get("name")
                .and_then(|v| v.as_str())
                .ok_or_else(|| Response::error(400, "name must be a string"))?;
            let activity = {
                let guard = lock_storage(inner)?;
                guard.rename_activity(id, name).map_err(storage_error)?
            };
            notify(inner, "activities");
            Ok(Response::json(200, &activity))
        }
        ("GET", ["tags"]) => {
            let guard = lock_storage(inner)?;
            let tags = guard.list_tags().map_err(storage_error)?;
            Ok(Response::json(200, &tags))
        }
        ("POST", ["tags"]) => {
            let mut input: TagInput = parse_body(request)?;
            input.id = None;
            if input.name.trim().is_empty() {
                return Err(Response::error(400, "Tag name must not be empty"));
            }
            let existing = storage_tag_by_name(inner, input.name.trim())?;
            if let Some(tag) = existing {
                return Ok(Response::json(200, &tag));
            }
            let tag = {
                let guard = lock_storage(inner)?;
                guard.save_tag(input).map_err(storage_error)?
            };
            notify(inner, "tags");
            Ok(Response::json(201, &tag))
        }
        ("GET", ["tags", id]) => {
            let id = parse_id(id, "tag")?;
            let guard = lock_storage(inner)?;
            let tag = guard.get_tag(id).map_err(storage_error)?;
            Ok(Response::json(200, &tag))
        }
        ("PUT", ["tags", id]) | ("PATCH", ["tags", id]) => {
            let id = parse_id(id, "tag")?;
            let mut input: TagInput = parse_body(request)?;
            input.id = Some(id);
            let tag = {
                let guard = lock_storage(inner)?;
                guard.save_tag(input).map_err(storage_error)?
            };
            notify(inner, "tags");
            Ok(Response::json(200, &tag))
        }
        ("DELETE", ["tags", id]) => {
            let id = parse_id(id, "tag")?;
            {
                let guard = lock_storage(inner)?;
                guard.delete_tag(id).map_err(storage_error)?;
            }
            notify(inner, "tags");
            Ok(Response::empty(204))
        }
        ("GET", ["entries"]) => list_entries_response(request, inner),
        ("POST", ["entries"]) => {
            let mut input: EntryInput = parse_body(request)?;
            input.id = None;
            let entry = {
                let guard = lock_storage(inner)?;
                guard.save_entry(input).map_err(storage_error)?
            };
            notify(inner, "entries");
            Ok(Response::json(201, &entry))
        }
        ("POST", ["entries", "delete"]) => {
            #[derive(Default, serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct DeleteEntriesRequest {
                ids: Vec<i64>,
            }
            let body: DeleteEntriesRequest = parse_body(request)?;
            let deleted = {
                let mut guard = lock_storage(inner)?;
                guard.delete_entries(&body.ids).map_err(storage_error)?
            };
            notify(inner, "entries");
            Ok(Response::json(200, &json!({ "deleted": deleted })))
        }
        ("GET", ["entries", id]) => {
            let id = parse_id(id, "entry")?;
            let guard = lock_storage(inner)?;
            let entry = guard.get_entry(id).map_err(storage_error)?;
            Ok(Response::json(200, &entry))
        }
        ("PUT", ["entries", id]) => {
            let id = parse_id(id, "entry")?;
            let mut input: EntryInput = parse_body(request)?;
            input.id = Some(id);
            let entry = {
                let guard = lock_storage(inner)?;
                guard.save_entry(input).map_err(storage_error)?
            };
            notify(inner, "entries");
            Ok(Response::json(200, &entry))
        }
        ("DELETE", ["entries", id]) => {
            let id = parse_id(id, "entry")?;
            {
                let guard = lock_storage(inner)?;
                guard.delete_entry(id).map_err(storage_error)?;
            }
            notify(inner, "entries");
            Ok(Response::empty(204))
        }
        ("GET", ["summary"]) => summary_response(request, inner),
        ("GET", ["settings"]) => {
            let guard = lock_storage(inner)?;
            let settings = guard.get_settings().map_err(storage_error)?;
            drop(guard);
            let value = serde_json::to_value(settings).map_err(|e| Response::error(500, e.to_string()))?;
            Ok(Response::json(200, &sanitize_settings(value)))
        }
        ("PATCH", ["settings"]) => patch_settings(request, inner),
        ("GET", ["files"]) => {
            let guard = lock_storage(inner)?;
            let files = guard.list_data_files().map_err(storage_error)?;
            Ok(Response::json(200, &files))
        }
        ("GET", ["files", kind, name]) => {
            let guard = lock_storage(inner)?;
            let bytes = guard.read_data_file_bytes(kind, name).map_err(storage_error)?;
            drop(guard);
            let content_type = content_type_for(name);
            let disposition = format!("attachment; filename=\"{}\"", name.replace('"', ""));
            Ok(Response::bytes(
                200,
                content_type,
                bytes,
                vec![
                    ("Content-Disposition".to_string(), disposition),
                ],
            ))
        }
        ("POST", ["backup"]) => {
            #[derive(Default, serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct BackupRequest {
                filename: Option<String>,
            }
            let body: BackupRequest = parse_body_default(request)?;
            let filename = body
                .filename
                .filter(|n| !n.trim().is_empty())
                .unwrap_or_else(default_backup_name);
            let path = {
                let guard = lock_storage(inner)?;
                guard.backup_database(&filename).map_err(storage_error)?
            };
            Ok(Response::json(200, &json!({ "path": path })))
        }
        ("POST", ["show-window"]) => {
            if let Some(app) = &inner.app {
                crate::tray::show_main_window(app);
            }
            Ok(Response::json(200, &json!({ "ok": true })))
        }
        _ => Err(Response::error(404, "Not found")),
    }
}

fn storage_tag_by_name(inner: &ApiInner, name: &str) -> Result<Option<Tag>, Response> {
    let guard = lock_storage(inner)?;
    let tags = guard.list_tags().map_err(storage_error)?;
    Ok(tags
        .into_iter()
        .find(|t| t.name.eq_ignore_ascii_case(name)))
}

fn sanitize_settings(mut value: Value) -> Value {
    if let Some(obj) = value.as_object_mut() {
        obj.remove("apiToken");
    }
    value
}

fn patch_settings(request: &Request, inner: &ApiInner) -> Result<Response, Response> {
    const ALLOWED: &[&str] = &[
        "background",
        "buttonColor",
        "language",
        "recordingBelowTwoMinutes",
        "timeCorrection",
        "showArchive",
        "showTags",
        "showNotes",
        "markOverlaps",
        "dateFormat",
        "dateSeparator",
        "durationFormat",
        "timeFormat",
        "decimalSeparator",
        "firstDayOfWeek",
        "exportDateFormat",
        "exportSort",
        "pdfCombine",
        "pdfPaperSize",
        "pdfOrientation",
        "pdfTitle",
    ];
    let value = parse_value(request)?;
    let obj = value
        .as_object()
        .ok_or_else(|| Response::error(400, "Expected a JSON object"))?;
    for key in obj.keys() {
        if !ALLOWED.contains(&key.as_str()) {
            return Err(Response::error(
                400,
                format!("Setting '{key}' cannot be changed via the API"),
            ));
        }
    }
    let saved = {
        let guard = lock_storage(inner)?;
        let current = guard.get_settings().map_err(storage_error)?;
        let mut merged = serde_json::to_value(&current).map_err(|e| Response::error(500, e.to_string()))?;
        if let Some(merged_obj) = merged.as_object_mut() {
            for (key, val) in obj {
                merged_obj.insert(key.clone(), val.clone());
            }
        }
        let next: Settings = serde_json::from_value(merged)
            .map_err(|e| Response::error(400, format!("Invalid settings: {e}")))?;
        guard.save_settings(next).map_err(storage_error)?
    };
    notify(inner, "settings");
    let value = serde_json::to_value(saved).map_err(|e| Response::error(500, e.to_string()))?;
    Ok(Response::json(200, &sanitize_settings(value)))
}

fn filter_entries(entries: Vec<Entry>, query: &HashMap<String, String>) -> Result<Vec<Entry>, Response> {
    let from_ms = query_opt_i64(query, "fromMs")?.or(query_opt_i64(query, "from")?);
    let to_ms = query_opt_i64(query, "toMs")?.or(query_opt_i64(query, "to")?);
    let client_id = query_opt_i64(query, "clientId")?;
    let project_id = query_opt_i64(query, "projectId")?;
    let activity_id = query_opt_i64(query, "activityId")?;
    let tag_id = query_opt_i64(query, "tagId")?;
    let is_pause = query_bool(query, "isPause")?;
    let mut out: Vec<Entry> = entries
        .into_iter()
        .filter(|e| {
            if let Some(from) = from_ms {
                if e.start_ms < from {
                    return false;
                }
            }
            if let Some(to) = to_ms {
                if e.start_ms > to {
                    return false;
                }
            }
            if let Some(cid) = client_id {
                if e.client_id != cid {
                    return false;
                }
            }
            if let Some(pid) = project_id {
                if e.project_id != pid {
                    return false;
                }
            }
            if let Some(aid) = activity_id {
                if e.activity_id != aid {
                    return false;
                }
            }
            if let Some(tid) = tag_id {
                if !e.tags.iter().any(|t| t.id == tid) {
                    return false;
                }
            }
            if let Some(pause) = is_pause {
                if e.is_pause != pause {
                    return false;
                }
            }
            true
        })
        .collect();
    if let Some(sort) = query.get("sort") {
        if sort.eq_ignore_ascii_case("desc") {
            out.reverse();
        }
    }
    Ok(out)
}

fn list_entries_response(request: &Request, inner: &ApiInner) -> Result<Response, Response> {
    let mut entries = {
        let guard = lock_storage(inner)?;
        guard.list_entries().map_err(storage_error)?
    };
    entries = filter_entries(entries, &request.query)?;
    let offset = query_opt_i64(&request.query, "offset")?.unwrap_or(0).max(0) as usize;
    let limit = query_opt_i64(&request.query, "limit")?.filter(|l| *l >= 0).map(|l| l as usize);
    if offset > 0 {
        entries = entries.into_iter().skip(offset).collect();
    }
    if let Some(limit) = limit {
        entries.truncate(limit);
    }
    Ok(Response::json(200, &entries))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SummaryTotals {
    entry_count: i64,
    duration_ms: i64,
    pause_ms: i64,
    net_ms: i64,
    turnover_cents: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SummaryGroup {
    key: String,
    label: String,
    entry_count: i64,
    duration_ms: i64,
    pause_ms: i64,
    net_ms: i64,
    turnover_cents: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SummaryResponse {
    totals: SummaryTotals,
    groups: Vec<SummaryGroup>,
}

fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719468;
    let era = (if z >= 0 { z } else { z - 146096 }) / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = (if y >= 0 { y } else { y - 399 }) / 400;
    let yoe = y - era * 400;
    let mp = if m > 2 { m as i64 - 3 } else { m as i64 + 9 };
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

fn group_key(entry: &Entry, group_by: &str) -> (String, String) {
    match group_by {
        "day" => {
            let (y, m, d) = civil_from_days(entry.start_ms.div_euclid(86_400_000));
            let key = format!("{y:04}-{m:02}-{d:02}");
            (key.clone(), key)
        }
        "week" => {
            let days = entry.start_ms.div_euclid(86_400_000);
            let monday = days - (days + 3).rem_euclid(7);
            let thursday = monday + 3;
            let (iy, _, _) = civil_from_days(thursday);
            let jan1 = days_from_civil(iy, 1, 1);
            let week = (thursday - jan1) / 7 + 1;
            let key = format!("{iy:04}-W{week:02}");
            (key.clone(), key)
        }
        "month" => {
            let (y, m, _) = civil_from_days(entry.start_ms.div_euclid(86_400_000));
            let key = format!("{y:04}-{m:02}");
            (key.clone(), key)
        }
        "client" => (entry.client_id.to_string(), entry.client_name.clone()),
        "project" => (entry.project_id.to_string(), entry.project_name.clone()),
        "activity" => (entry.activity_id.to_string(), entry.activity_name.clone()),
        _ => ("all".to_string(), "all".to_string()),
    }
}

fn summary_response(request: &Request, inner: &ApiInner) -> Result<Response, Response> {
    let group_by = request
        .query
        .get("groupBy")
        .cloned()
        .unwrap_or_else(|| "day".to_string())
        .to_lowercase();
    if !matches!(
        group_by.as_str(),
        "day" | "week" | "month" | "client" | "project" | "activity" | "all"
    ) {
        return Err(Response::error(
            400,
            "groupBy must be one of day, week, month, client, project, activity or all",
        ));
    }
    let entries = {
        let guard = lock_storage(inner)?;
        guard.list_entries().map_err(storage_error)?
    };
    let entries = filter_entries(entries, &request.query)?;
    let mut totals = SummaryTotals {
        entry_count: 0,
        duration_ms: 0,
        pause_ms: 0,
        net_ms: 0,
        turnover_cents: 0,
    };
    let mut groups: HashMap<String, SummaryGroup> = HashMap::new();
    for entry in &entries {
        let duration = entry.end_ms - entry.start_ms;
        let turnover = if entry.is_pause {
            0i64
        } else {
            let rate = entry.hourly_rate_cents.unwrap_or(0) as i128;
            (rate * duration as i128 / 3_600_000) as i64
        };
        totals.entry_count += 1;
        totals.duration_ms += duration;
        if entry.is_pause {
            totals.pause_ms += duration;
        } else {
            totals.net_ms += duration;
            totals.turnover_cents += turnover;
        }
        let (key, label) = group_key(entry, &group_by);
        let group = groups.entry(key.clone()).or_insert(SummaryGroup {
            key,
            label,
            entry_count: 0,
            duration_ms: 0,
            pause_ms: 0,
            net_ms: 0,
            turnover_cents: 0,
        });
        group.entry_count += 1;
        group.duration_ms += duration;
        if entry.is_pause {
            group.pause_ms += duration;
        } else {
            group.net_ms += duration;
            group.turnover_cents += turnover;
        }
    }
    let mut groups: Vec<SummaryGroup> = groups.into_values().collect();
    if matches!(group_by.as_str(), "client" | "project" | "activity") {
        groups.sort_by(|a, b| a.label.to_lowercase().cmp(&b.label.to_lowercase()));
    } else {
        groups.sort_by(|a, b| a.key.cmp(&b.key));
    }
    Ok(Response::json(200, &SummaryResponse { totals, groups }))
}

fn default_backup_name() -> String {
    let now = now_ms();
    let days = now.div_euclid(86_400_000);
    let (y, m, d) = civil_from_days(days);
    let secs = now.div_euclid(1000).rem_euclid(86_400);
    format!(
        "backup-{y:04}{m:02}{d:02}-{:02}{:02}{:02}.db",
        secs / 3600,
        (secs % 3600) / 60,
        secs % 60
    )
}

fn content_type_for(name: &str) -> &'static str {
    let lower = name.to_lowercase();
    if lower.ends_with(".csv") {
        "text/csv; charset=utf-8"
    } else if lower.ends_with(".html") || lower.ends_with(".htm") {
        "text/html; charset=utf-8"
    } else if lower.ends_with(".pdf") {
        "application/pdf"
    } else {
        "application/octet-stream"
    }
}

fn openapi_doc() -> Value {
    let operation = |summary: &str| {
        json!({
            "summary": summary,
            "security": [{ "bearerAuth": [] }],
            "responses": {
                "200": { "description": "OK" },
                "400": { "description": "Bad request" },
                "401": { "description": "Unauthorized" },
                "404": { "description": "Not found" },
                "409": { "description": "Conflict" }
            }
        })
    };
    json!({
        "openapi": "3.0.3",
        "info": {
            "title": "XA3 TimeLog API",
            "version": env!("CARGO_PKG_VERSION"),
            "description": "Local JSON API for XA3 TimeLog. Authenticate with Authorization: Bearer <token> or X-API-Key. Timestamps are Unix epoch milliseconds."
        },
        "servers": [{ "url": "/api/v1" }],
        "components": {
            "securitySchemes": {
                "bearerAuth": { "type": "http", "scheme": "bearer" }
            }
        },
        "security": [{ "bearerAuth": [] }],
        "paths": {
            "/status": { "get": operation("Timer, selection and version") },
            "/selection": {
                "get": operation("Get current selection"),
                "put": operation("Set selection (clientId, projectId, activityId)")
            },
            "/timer": {
                "get": operation("Get active timer or null"),
                "patch": operation("Update active timer activityId/notes/tagIds")
            },
            "/timer/start": { "post": operation("Start recording (optional clientId, projectId, activityId, startMs, notes, tagIds)") },
            "/timer/pause": { "post": operation("Pause recording") },
            "/timer/continue": { "post": operation("Continue paused recording") },
            "/timer/stop": { "post": operation("Stop recording (optional endMs, behavior: auto|save|discard)") },
            "/clients": {
                "get": operation("List clients (?includeArchived=true)"),
                "post": operation("Create client {name}")
            },
            "/clients/{id}": {
                "get": operation("Get client"),
                "put": operation("Rename client {name}"),
                "patch": operation("Update client {name?, archived?}"),
                "delete": operation("Delete client")
            },
            "/projects": {
                "get": operation("List projects (?clientId=&includeArchived=true)"),
                "post": operation("Create project {clientId, name, hourlyRateCents?}")
            },
            "/projects/{id}": {
                "get": operation("Get project"),
                "put": operation("Update project {clientId, name, hourlyRateCents?}"),
                "patch": operation("Update project fields {clientId?, name?, hourlyRateCents?, archived?}"),
                "delete": operation("Delete project")
            },
            "/projects/{projectId}/activities": { "get": operation("List activities linked to project") },
            "/projects/{projectId}/activities/{activityId}": {
                "post": operation("Link global activity to project"),
                "delete": operation("Unlink activity and delete project entries for it")
            },
            "/activities": {
                "get": operation("List all activities or project activities (?projectId=)"),
                "post": operation("Create/reuse activity {projectId, name}")
            },
            "/activities/{id}": {
                "get": operation("Get activity"),
                "put": operation("Rename activity {name}"),
                "patch": operation("Rename activity {name}")
            },
            "/tags": {
                "get": operation("List tags"),
                "post": operation("Create or reuse tag {name}")
            },
            "/tags/{id}": {
                "get": operation("Get tag"),
                "put": operation("Rename tag {name}"),
                "patch": operation("Rename tag {name}"),
                "delete": operation("Delete tag")
            },
            "/entries": {
                "get": operation("List entries (?fromMs=&toMs=&clientId=&projectId=&activityId=&tagId=&isPause=&sort=desc&limit=&offset=)"),
                "post": operation("Create entry {projectId, activityId, startMs, endMs, notes?, isPause?, tagIds?}")
            },
            "/entries/{id}": {
                "get": operation("Get entry"),
                "put": operation("Update entry"),
                "delete": operation("Delete entry")
            },
            "/entries/delete": { "post": operation("Delete entries {ids: [..]}") },
            "/summary": { "get": operation("Aggregate duration and turnover (?fromMs=&toMs=&groupBy=day|week|month|client|project|activity|all plus entry filters)") },
            "/settings": {
                "get": operation("Get settings (API token omitted)"),
                "patch": operation("Update safe display/format settings")
            },
            "/files": { "get": operation("List exports and backups") },
            "/files/{kind}/{name}": { "get": operation("Download export or backup (kind=export|backup)") },
            "/backup": { "post": operation("Create database backup {filename?}") },
            "/show-window": { "post": operation("Show and focus the main window") },
            "/events": { "get": operation("Server-sent events stream of state changes") }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::net::TcpStream as TestStream;
    use std::path::PathBuf;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "timelog-api-test-{name}-{}-{}",
            std::process::id(),
            now_ms()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn free_port() -> u16 {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.local_addr().unwrap().port()
    }

    fn raw_request(port: u16, method: &str, path: &str, token: Option<&str>, body: Option<&str>) -> (u16, String) {
        let mut stream = TestStream::connect(("127.0.0.1", port)).unwrap();
        let body_bytes = body.unwrap_or("").as_bytes();
        let mut request = format!(
            "{method} {path} HTTP/1.1\r\nHost: localhost\r\nContent-Length: {}\r\nConnection: close\r\n",
            body_bytes.len()
        );
        if let Some(token) = token {
            request.push_str(&format!("Authorization: Bearer {token}\r\n"));
        }
        if body.is_some() {
            request.push_str("Content-Type: application/json\r\n");
        }
        request.push_str("\r\n");
        stream.write_all(request.as_bytes()).unwrap();
        if !body_bytes.is_empty() {
            stream.write_all(body_bytes).unwrap();
        }
        let mut response = String::new();
        stream.read_to_string(&mut response).unwrap();
        let status = response
            .lines()
            .next()
            .and_then(|line| line.split_whitespace().nth(1))
            .and_then(|code| code.parse::<u16>().ok())
            .unwrap_or(0);
        let body = response
            .split_once("\r\n\r\n")
            .map(|(_, b)| b.to_string())
            .unwrap_or_default();
        (status, body)
    }

    #[test]
    fn api_auth_crud_and_timer_flow() {
        let dir = temp_dir("flow");
        let storage = Storage::open_in_memory(&dir).unwrap();
        let shared = Arc::new(Mutex::new(storage));
        let port = free_port();
        let server = ApiServer::start(
            shared.clone(),
            port,
            "secret".to_string(),
            false,
            false,
            None,
        )
        .unwrap();

        let (status, _) = raw_request(port, "GET", "/api/v1/status", None, None);
        assert_eq!(status, 401);

        let (status, body) = raw_request(
            port,
            "POST",
            "/api/v1/clients",
            Some("secret"),
            Some(r#"{"name":"Client A"}"#),
        );
        assert_eq!(status, 201, "{body}");
        let client: Client = serde_json::from_str(&body).unwrap();

        let (status, body) = raw_request(
            port,
            "POST",
            "/api/v1/projects",
            Some("secret"),
            Some(&format!(
                r#"{{"clientId":{},"name":"Project A","hourlyRateCents":6000}}"#,
                client.id
            )),
        );
        assert_eq!(status, 201, "{body}");
        let project: Project = serde_json::from_str(&body).unwrap();

        let (status, body) = raw_request(
            port,
            "POST",
            "/api/v1/activities",
            Some("secret"),
            Some(&format!(r#"{{"projectId":{},"name":"Work"}}"#, project.id)),
        );
        assert_eq!(status, 201, "{body}");
        let activity: Activity = serde_json::from_str(&body).unwrap();

        let (status, body) = raw_request(
            port,
            "PUT",
            "/api/v1/selection",
            Some("secret"),
            Some(&format!(
                r#"{{"clientId":{},"projectId":{},"activityId":{}}}"#,
                client.id, project.id, activity.id
            )),
        );
        assert_eq!(status, 200, "{body}");

        let start_ms = now_ms() - 10 * 60 * 1000;
        let (status, body) = raw_request(
            port,
            "POST",
            "/api/v1/timer/start",
            Some("secret"),
            Some(&format!(r#"{{"startMs":{start_ms},"notes":"hello"}}"#)),
        );
        assert_eq!(status, 201, "{body}");
        let timer: ActiveTimer = serde_json::from_str(&body).unwrap();
        assert_eq!(timer.activity_id, activity.id);

        let (status, _) = raw_request(
            port,
            "POST",
            "/api/v1/timer/start",
            Some("secret"),
            Some("{}"),
        );
        assert_eq!(status, 409);

        let (status, body) = raw_request(port, "POST", "/api/v1/timer/pause", Some("secret"), None);
        assert_eq!(status, 200, "{body}");
        let paused: ActiveTimer = serde_json::from_str(&body).unwrap();
        assert!(paused.is_pause);

        let (status, body) = raw_request(port, "POST", "/api/v1/timer/continue", Some("secret"), None);
        assert_eq!(status, 200, "{body}");

        let (status, body) = raw_request(
            port,
            "POST",
            "/api/v1/timer/stop",
            Some("secret"),
            Some(r#"{"behavior":"save"}"#),
        );
        assert_eq!(status, 200, "{body}");
        let outcome: crate::timer::StopOutcome = serde_json::from_str(&body).unwrap();
        assert!(outcome.saved);
        assert!(outcome.entry.is_some());

        let (status, body) = raw_request(port, "GET", "/api/v1/entries", Some("secret"), None);
        assert_eq!(status, 200, "{body}");
        let entries: Vec<Entry> = serde_json::from_str(&body).unwrap();
        assert_eq!(entries.len(), 3);
        assert_eq!(entries.iter().filter(|e| e.is_pause).count(), 1);

        let (status, body) = raw_request(
            port,
            "GET",
            "/api/v1/summary?groupBy=client",
            Some("secret"),
            None,
        );
        assert_eq!(status, 200, "{body}");
        let summary: Value = serde_json::from_str(&body).unwrap();
        assert_eq!(summary["totals"]["entryCount"], 3);
        assert_eq!(summary["groups"][0]["label"], "Client A");

        let (status, body) = raw_request(port, "GET", "/api/v1/settings", Some("secret"), None);
        assert_eq!(status, 200, "{body}");
        assert!(!body.contains("apiToken"));

        let (status, _) = raw_request(
            port,
            "PATCH",
            "/api/v1/settings",
            Some("secret"),
            Some(r#"{"apiEnabled":true}"#),
        );
        assert_eq!(status, 400);

        let (status, body) = raw_request(
            port,
            "PATCH",
            "/api/v1/settings",
            Some("secret"),
            Some(r#"{"showNotes":false}"#),
        );
        assert_eq!(status, 200, "{body}");
        let settings: Value = serde_json::from_str(&body).unwrap();
        assert_eq!(settings["showNotes"], false);

        let (status, body) = raw_request(port, "GET", "/openapi.json", Some("secret"), None);
        assert_eq!(status, 200);
        assert!(body.contains("/timer/start"));

        server.stop();
        drop(shared);
        fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn api_events_stream_emits_state_changes() {
        let dir = temp_dir("events");
        let storage = Storage::open_in_memory(&dir).unwrap();
        let shared = Arc::new(Mutex::new(storage));
        let port = free_port();
        let server = ApiServer::start(
            shared.clone(),
            port,
            "secret".to_string(),
            false,
            true,
            None,
        )
        .unwrap();

        let mut stream = TestStream::connect(("127.0.0.1", port)).unwrap();
        stream
            .write_all(
                b"GET /api/v1/events?token=secret HTTP/1.1\r\nHost: localhost\r\n\r\n",
            )
            .unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        let mut buf = [0u8; 512];
        let mut first_buf = Vec::new();
        while !String::from_utf8_lossy(&first_buf).contains("event: ready") {
            let n = stream.read(&mut buf).unwrap();
            if n == 0 {
                break;
            }
            first_buf.extend_from_slice(&buf[..n]);
        }
        let first = String::from_utf8_lossy(&first_buf).to_string();
        assert!(first.contains("text/event-stream"), "{first}");
        assert!(first.contains("event: ready"), "{first}");

        let (status, _) = raw_request(
            port,
            "POST",
            "/api/v1/clients",
            Some("secret"),
            Some(r#"{"name":"Event Client"}"#),
        );
        assert_eq!(status, 201);

        stream
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        let mut event_buf = Vec::new();
        let deadline = Instant::now() + Duration::from_secs(3);
        while Instant::now() < deadline {
            match stream.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => {
                    event_buf.extend_from_slice(&buf[..n]);
                    if String::from_utf8_lossy(&event_buf).contains("\"clients\"") {
                        break;
                    }
                }
                Err(_) => break,
            }
        }
        let text = String::from_utf8_lossy(&event_buf).to_string();
        assert!(text.contains("\"clients\""), "events: {text}");
        drop(stream);

        server.stop();
        drop(shared);
        fs::remove_dir_all(dir).ok();
    }
}
