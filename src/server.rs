//! The local web server behind the window. It only listens on this computer and
//! answers only requests that carry the token of the running app.

use crate::accounts_book::is_reserved;
use crate::config::*;
use crate::engine::Engine;
use crate::fansite::GROUPS;
use crate::i18n::LANGUAGES;
use crate::{net, win};
use fancy_regex::Regex;
use serde_json::{Map, Value, json};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::sync::Arc;
use std::sync::LazyLock;
use std::thread;
use tiny_http::{Header, Method, Request, Response, Server, StatusCode};

/// A fixed port keeps the theme and the last tab, which the page stores per address.
const PORT: u16 = 47811;

const FILES: [(&str, &str, &str); 4] = [
    ("index.html", "text/html; charset=utf-8", include_str!("../web/index.html")),
    ("app.js", "text/javascript; charset=utf-8", include_str!("../web/app.js")),
    ("i18n.js", "text/javascript; charset=utf-8", include_str!("../web/i18n.js")),
    ("style.css", "text/css; charset=utf-8", include_str!("../web/style.css")),
];

pub struct App {
    pub engine: Arc<Engine>,
    pub token: String,
    /// Brings the window to the front; false when there is no window.
    pub show: Box<dyn Fn() -> bool + Send + Sync>,
    pub pick_folder: fn(&str) -> Option<String>,
}

pub fn listen() -> Result<(Server, u16), String> {
    let server = Server::http(("127.0.0.1", PORT)).or_else(|_| Server::http(("127.0.0.1", 0)));
    let server = server.map_err(|e| e.to_string())?;
    let port = server.server_addr().to_ip().map_or(PORT, |a| a.port());
    Ok((server, port))
}

pub fn serve(server: Server, app: Arc<App>) {
    thread::spawn(move || {
        for request in server.incoming_requests() {
            let app = app.clone();
            thread::spawn(move || app.handle(request));
        }
    });
}

fn header(name: &str, value: &str) -> Header {
    Header::from_bytes(name, value).unwrap_or_else(|()| Header::from_bytes("X-Invalid", "1").expect("header"))
}

fn send(request: Request, code: u16, kind: &str, body: impl Into<Vec<u8>>) {
    let response = Response::from_data(body)
        .with_status_code(code)
        .with_header(header("Content-Type", kind))
        .with_header(header("Cache-Control", "no-store"));
    let _ = request.respond(response);
}

fn send_json(request: Request, code: u16, body: &Value) {
    send(request, code, "application/json; charset=utf-8", body.to_string());
}

fn percent_encode(text: &str) -> String {
    text.bytes().fold(String::with_capacity(text.len() * 2), |mut out, b| {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            _ => out += &format!("%{b:02X}"),
        }
        out
    })
}

fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = (bytes[i] == b'%').then(|| text.get(i + 1..i + 3)).flatten();
        match hex.and_then(|h| u8::from_str_radix(h, 16).ok()) {
            Some(b) => {
                out.push(b);
                i += 3;
            }
            None => {
                out.push(if bytes[i] == b'+' { b' ' } else { bytes[i] });
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn query(url: &str, name: &str) -> String {
    let pairs = url.split_once('?').map_or("", |(_, q)| q).split('&');
    let value = pairs.filter_map(|p| p.split_once('=')).find(|(k, _)| *k == name).map(|(_, v)| v);
    percent_decode(value.unwrap_or_default())
}

fn media_type(file: &str) -> &'static str {
    match file.rsplit('.').next().unwrap_or_default().to_lowercase().as_str() {
        "jpg" | "jpeg" => "image/jpeg",
        "png" => "image/png",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "heic" => "image/heic",
        "mp4" | "m4v" => "video/mp4",
        "mov" => "video/quicktime",
        "webm" => "video/webm",
        "mkv" => "video/x-matroska",
        _ => "application/octet-stream",
    }
}

/// "bytes=a-b", "bytes=a-" or "bytes=-n" -> first and last byte. Err = outside the file.
fn parse_range(value: &str, size: u64) -> Option<Result<(u64, u64), ()>> {
    let (from, to) = value.strip_prefix("bytes=")?.split(',').next()?.split_once('-')?;
    let last = size.checked_sub(1);
    let (start, end) = match (from.trim().parse::<u64>(), to.trim().parse::<u64>()) {
        (Ok(a), Ok(b)) => (a, b),
        (Ok(a), Err(_)) => (a, u64::MAX),
        (Err(_), Ok(n)) => (size.saturating_sub(n), u64::MAX),
        _ => return None,
    };
    let end = end.min(last.unwrap_or(0));
    Some(if last.is_none() || start > end { Err(()) } else { Ok((start, end)) })
}

// --------------------------------------------------------------------------- values sent by the page

fn text(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

fn float(v: &Value) -> Option<f64> {
    v.as_f64().or_else(|| v.as_str()?.trim().parse().ok()).filter(|n: &f64| n.is_finite())
}

fn truthy(v: &Value) -> bool {
    match v {
        Value::Bool(b) => *b,
        Value::Null => false,
        Value::Number(n) => n.as_f64() != Some(0.0),
        Value::String(s) => !s.is_empty(),
        _ => true,
    }
}

static TWITTER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)(?:twitter\.com|x\.com)/([^/?#]+)").unwrap());
static INSTAGRAM: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)instagram\.com/([^/?#]+)").unwrap());
static TIKTOK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)tiktok\.com/@([^/?#]+)").unwrap());

/// (platform, user name) from a profile link or a plain name.
fn parse_account(text: &str, fallback: &str) -> (String, String) {
    for (platform, regex) in [("twitter", &TWITTER), ("instagram", &INSTAGRAM), ("tiktok", &TIKTOK)] {
        if let Some(m) = regex.captures(text).ok().flatten().and_then(|c| c.get(1)) {
            return (platform.into(), m.as_str().trim_start_matches('@').into());
        }
    }
    (fallback.into(), text.trim_start_matches('@').into())
}

// --------------------------------------------------------------------------- requests

impl App {
    fn t(&self, key: &str) -> String {
        self.engine.lock().t(key, &[])
    }

    fn fail(&self, key: &str) -> Value {
        json!({"ok": false, "error": self.t(key)})
    }

    fn handle(&self, mut request: Request) {
        let url = request.url().to_string();
        let path = url.split('?').next().unwrap_or_default().to_string();
        if *request.method() == Method::Post {
            let sent = request.headers().iter().find(|h| h.field.equiv("X-Token")).map(|h| h.value.as_str());
            if sent != Some(self.token.as_str()) {
                return send_json(request, 403, &self.fail("unauthorized"));
            }
            let mut body = String::new();
            let read = request.as_reader().read_to_string(&mut body).is_ok();
            let body = if body.is_empty() { Some(json!({})) } else { serde_json::from_str(&body).ok() };
            let Some(body) = body.filter(|_| read) else {
                return send_json(request, 400, &self.fail("bad_request"));
            };
            return match self.api(&path, &body) {
                Some(answer) => send_json(request, 200, &answer),
                None => send_json(request, 404, &self.fail("not_found")),
            };
        }
        if !matches!(request.method(), Method::Get | Method::Head) {
            return send(request, 405, "text/plain", "");
        }
        if path.starts_with("/static/") || path == "/" || path == "/index.html" {
            let name = path.strip_prefix("/static/").unwrap_or("index.html");
            if !path.starts_with("/static/") && query(&url, "t") != self.token {
                return send(request, 403, "text/plain; charset=utf-8", self.t("opened_by_app"));
            }
            return match FILES.iter().find(|(n, _, _)| *n == name) {
                Some((_, kind, content)) => send(request, 200, kind, *content),
                None => send(request, 404, "text/plain", ""),
            };
        }
        if path == "/media" {
            if query(&url, "t") != self.token {
                return send(request, 403, "text/plain", "");
            }
            return self.media(request, &query(&url, "f"));
        }
        send(request, 404, "text/plain", "")
    }

    /// Sends a downloaded file, or the part of it the video player asks for.
    fn media(&self, request: Request, file: &str) {
        let folder = self.engine.lock().cfg.output_dir.clone();
        let inside = match (Path::new(file).canonicalize(), Path::new(&folder).canonicalize()) {
            (Ok(f), Ok(d)) => f.starts_with(d),
            _ => false,
        };
        let opened = inside.then(|| File::open(file).ok()).flatten();
        let Some((mut opened, meta)) = opened.and_then(|f| f.metadata().ok().filter(|m| m.is_file()).map(|m| (f, m)))
        else {
            return send(request, 404, "text/plain", "");
        };
        let size = meta.len();
        let range = request.headers().iter().find(|h| h.field.equiv("Range"));
        let range = range.and_then(|h| parse_range(h.value.as_str(), size));
        let mut headers = vec![
            header("Content-Type", media_type(file)),
            header("Accept-Ranges", "bytes"),
            header("Cache-Control", "private, max-age=86400"),
        ];
        let (code, start, length) = match range {
            Some(Err(())) => {
                let response = Response::empty(416).with_header(header("Content-Range", &format!("bytes */{size}")));
                let _ = request.respond(response);
                return;
            }
            Some(Ok((start, end))) => {
                headers.push(header("Content-Range", &format!("bytes {start}-{end}/{size}")));
                (206, start, end - start + 1)
            }
            None => (200, 0, size),
        };
        if opened.seek(SeekFrom::Start(start)).is_err() {
            return send(request, 404, "text/plain", "");
        }
        let response = Response::new(StatusCode(code), headers, opened.take(length), Some(length as usize), None)
            .with_chunked_threshold(usize::MAX); // always send Content-Length
        let _ = request.respond(response); // fails when the player stops reading; that is normal
    }

    fn media_url(&self, file: &str) -> String {
        format!("/media?f={}&t={}", percent_encode(file), self.token)
    }

    fn config(&self) -> Value {
        let cfg = self.engine.lock().cfg.clone();
        let mut all = json!(cfg);
        let labels = |pairs: &[(&str, &str)]| -> Value {
            Value::Object(pairs.iter().map(|(k, v)| (k.to_string(), json!(v))).collect::<Map<_, _>>())
        };
        all["platforms"] = labels(&PLATFORMS);
        all["cookie_choices"] = json!(COOKIE_CHOICES);
        all["instagram_modes"] =
            labels(&[("api", "Resmi API (Business Discovery)"), ("gallery-dl", "Çerez ile (gallery-dl)")]);
        all["default_templates"] = json!(default_templates());
        all["groups"] = labels(&GROUPS);
        all
    }

    fn api(&self, path: &str, body: &Value) -> Option<Value> {
        let engine = &self.engine;
        let key = text(&body["key"]);
        let id = text(&body["id"]);
        Some(match path {
            "/api/ping" => json!({"ok": true}),
            "/api/show" => json!({"ok": (self.show)()}),

            "/api/state" => {
                let mut inner = engine.lock();
                let mut answer = json!({
                    "status": inner.status, "running": inner.running, "progress": inner.progress,
                    "next_run": inner.next_run, "posts_version": inner.posts_version,
                    "logs": inner.logs_since(body["since"].as_u64().unwrap_or(0)),
                    "accounts_version": inner.accounts_version, "book": inner.book_status(),
                });
                if body["pv"].as_i64() != Some(inner.posts_version as i64) {
                    answer["posts"] = inner.serialize_posts(&|f| self.media_url(f)).into();
                    answer["events"] = inner.events();
                }
                answer
            }

            "/api/config" => self.config(),
            "/api/config/save" => {
                self.save_config(body);
                json!({"ok": true, "config": self.config()})
            }
            "/api/cookies/upload" => self.upload_cookies(body),

            "/api/accounts/add" => self.add_accounts(body),
            "/api/accounts/update" | "/api/accounts/delete" => {
                let found = if path.ends_with("delete") {
                    engine.delete_account(&id)
                } else {
                    let enabled = body.get("enabled").filter(|v| !v.is_null()).map(truthy);
                    engine.lock().update_account(&id, body["display"].as_str(), enabled)
                };
                if found {
                    json!({"ok": true, "book": engine.lock().book_status(), "config": self.config()})
                } else {
                    json!({"ok": false, "error": self.t("account_not_found"), "config": self.config()})
                }
            }

            "/api/events/set" => {
                let day = text(&body["date"]);
                if day.len() != 6 || !day.bytes().all(|b| b.is_ascii_digit()) {
                    return Some(self.fail("bad_date"));
                }
                engine.lock().set_event_name(&day, &text(&body["name"]));
                json!({"ok": true})
            }
            "/api/posts/date" => {
                let done = engine.lock().set_manual_date(&key, &text(&body["value"]));
                if done { json!({"ok": true}) } else { self.fail("bad_date") }
            }
            "/api/posts/bubble" => {
                let done = engine.lock().set_bubble(&key, truthy(&body["bubble"]));
                if done { json!({"ok": true}) } else { self.fail("post_not_found") }
            }

            "/api/start" => {
                let mut accounts = None;
                if body.get("id").is_some() {
                    let Some(account) = engine.lock().find_account(&id).cloned() else {
                        return Some(json!({"ok": false, "message": self.t("account_not_found")}));
                    };
                    accounts = Some(vec![account]);
                }
                let (ok, message) = engine.start(accounts);
                json!({"ok": ok, "message": message})
            }
            "/api/stop" => {
                engine.stop();
                json!({"ok": true})
            }

            "/api/copy-media" | "/api/reveal" | "/api/mark-copied" | "/api/unmark-copied" => {
                let Some(post) = engine.lock().find_post(&key) else { return Some(self.fail("post_not_found")) };
                if path.ends_with("mark-copied") {
                    engine.lock().set_copied(&key, path == "/api/mark-copied");
                    return Some(json!({"ok": true}));
                }
                let files: Vec<String> = post.files.into_iter().filter(|f| Path::new(f).is_file()).collect();
                if files.is_empty() {
                    return Some(self.fail("file_missing"));
                }
                if path == "/api/reveal" {
                    win::reveal(&files[0]);
                    return Some(json!({"ok": true}));
                }
                if !win::copy_files(&files) {
                    return Some(self.fail("clipboard_busy"));
                }
                engine.lock().set_copied(&key, true);
                json!({"ok": true, "count": files.len()})
            }

            "/api/open-url" => {
                let url = text(&body["url"]);
                if url.starts_with("https://") || url.starts_with("http://") {
                    win::open(&url);
                }
                json!({"ok": true})
            }
            "/api/open-folder" => {
                let folder = engine.lock().cfg.output_dir.clone();
                let _ = std::fs::create_dir_all(&folder);
                if Path::new(&folder).is_dir() {
                    win::open(&folder);
                }
                json!({"ok": true})
            }
            "/api/pick-folder" => {
                let folder = engine.lock().cfg.output_dir.clone();
                json!({"ok": true, "path": (self.pick_folder)(&folder).unwrap_or_default()})
            }

            "/api/ig/find-id" => match net::ig_find_account(&text(&body["token"]), &text(&body["version"])) {
                Ok(Some((page, id, user))) => json!({"ok": true, "id": id, "username": user, "page": page}),
                Ok(None) => self.fail("ig_no_business"),
                Err(e) => json!({"ok": false, "error": engine.graph_message(e)}),
            },
            "/api/ig/extend" => {
                let f = |k: &str| text(&body[k]);
                match net::ig_extend_token(&f("app_id"), &f("app_secret"), &f("token"), &f("version")) {
                    Ok((token, seconds)) => json!({"ok": true, "token": token, "days": seconds.map(|s| s / 86400)}),
                    Err(e) => json!({"ok": false, "error": engine.graph_message(e)}),
                }
            }
            "/api/ig/test" => {
                let cfg = engine.lock().cfg.clone();
                let Some(target) = cfg.accounts.iter().find(|a| a.platform == "instagram") else {
                    return Some(self.fail("ig_no_account_in_list"));
                };
                match net::ig_media(&cfg, &target.username, None, 5) {
                    Ok(page) => {
                        let n = page.items.len().to_string();
                        let message = engine.lock().t("ig_test_ok", &[("user", &page.username), ("n", &n)]);
                        json!({"ok": true, "message": message})
                    }
                    Err(e) => json!({"ok": false, "error": engine.graph_message(e)}),
                }
            }
            _ => return None,
        })
    }

    fn save_config(&self, body: &Value) {
        let mut inner = self.engine.lock();
        let old_dir = inner.cfg.output_dir.clone();
        let old_language = inner.cfg.language.clone();
        let c = &mut inner.cfg;
        let sent = |key: &str| body.get(key).filter(|v| !v.is_null());
        let set_text = |key: &str, target: &mut String| {
            if let Some(v) = sent(key) {
                *target = text(v);
            }
        };
        let set_bool = |key: &str, target: &mut bool| {
            if let Some(v) = sent(key) {
                *target = truthy(v);
            }
        };
        let set_int = |key: &str, target: &mut i64, min: i64, max: i64| {
            if let Some(n) = sent(key).and_then(float) {
                *target = (n as i64).clamp(min, max);
            }
        };
        set_text("output_dir", &mut c.output_dir);
        set_text("instagram_mode", &mut c.instagram_mode);
        set_text("language", &mut c.language);
        set_text("ig_user_id", &mut c.ig_user_id);
        set_text("ig_token", &mut c.ig_token);
        set_text("fb_app_id", &mut c.fb_app_id);
        set_text("fb_app_secret", &mut c.fb_app_secret);
        set_text("graph_version", &mut c.graph_version);
        set_bool("photos", &mut c.photos);
        set_bool("videos", &mut c.videos);
        set_bool("twitter_retweets", &mut c.twitter_retweets);
        set_bool("instagram_reels", &mut c.instagram_reels);
        set_bool("instagram_stories", &mut c.instagram_stories);
        set_bool("only_new", &mut c.only_new);
        set_bool("fetch_on_start", &mut c.fetch_on_start);
        set_bool("auto_repeat", &mut c.auto_repeat);
        set_int("utc_offset", &mut c.utc_offset, -12, 14);
        set_int("max_posts", &mut c.max_posts, 0, 1_000_000);
        set_int("repeat_minutes", &mut c.repeat_minutes, 5, 100_000);
        if let Some(n) = sent("sleep").and_then(float) {
            c.sleep = n.clamp(0.0, 3600.0);
        }
        if c.output_dir.trim().is_empty() {
            c.output_dir = old_dir.clone();
        }
        if let Some(templates) = body["templates"].as_object() {
            let defaults = default_templates();
            for (p, _) in PLATFORMS {
                let value = templates.get(p).map(text).filter(|t| !t.is_empty());
                *c.templates.get_mut(p) = value.unwrap_or_else(|| defaults.get(p).clone());
            }
        }
        if let Some(cookies) = body["cookies"].as_object() {
            for (p, v) in cookies.iter().filter(|(p, v)| is_platform(p) && v.is_object()) {
                let mode = v["mode"].as_str().unwrap_or(COOKIE_NONE).to_string();
                *c.cookies.get_mut(p) = Cookie { mode, file: text(&v["file"]) };
            }
        }
        if !LANGUAGES.contains(&c.language.as_str()) {
            c.language = "en".into();
        }
        c.save();
        if inner.cfg.language != old_language && !inner.running {
            inner.status = inner.t("ready", &[]);
        }
        inner.posts_version += 1; // the texts have to be built again
        if inner.cfg.output_dir != old_dir {
            let engine = self.engine.clone();
            thread::spawn(move || engine.rescan());
        }
    }

    fn upload_cookies(&self, body: &Value) -> Value {
        let (platform, content) = (text(&body["platform"]), text(&body["content"]));
        if !is_platform(&platform) || content.trim().is_empty() {
            return self.fail("invalid_file");
        }
        // "#HttpOnly_" lines are cookies too, although they look like comments
        let names: Vec<&str> = content
            .lines()
            .filter(|l| !l.starts_with('#') || l.starts_with("#HttpOnly_"))
            .map(|l| l.split('\t').collect::<Vec<_>>())
            .filter(|f| f.len() >= 7)
            .map(|f| f[5])
            .collect();
        if names.is_empty() {
            return self.fail("not_cookies_txt");
        }
        let file = app_dir().join(format!("{}_cookies.txt", if platform == "twitter" { "x" } else { &platform }));
        if let Err(e) = std::fs::write(&file, &content) {
            return json!({"ok": false, "error": e.to_string()});
        }
        let needed = match platform.as_str() {
            "twitter" => Some("auth_token"),
            "instagram" => Some("sessionid"),
            _ => None,
        };
        let warning = {
            let mut inner = self.engine.lock();
            *inner.cfg.cookies.get_mut(&platform) =
                Cookie { mode: COOKIE_FILE.into(), file: file.display().to_string() };
            inner.cfg.save();
            let missing = needed.filter(|n| !names.contains(n));
            missing.map(|n| inner.t("cookie_missing", &[("name", n)])).unwrap_or_default()
        };
        json!({"ok": true, "warning": warning, "config": self.config()})
    }

    fn add_accounts(&self, body: &Value) -> Value {
        let fallback = body["platform"].as_str().filter(|p| is_platform(p)).unwrap_or("twitter");
        let group = body["group"].as_str().filter(|g| GROUPS.iter().any(|(k, _)| k == g)).unwrap_or("group");
        // member columns only hold FanSites; only the group has official accounts
        let kind = if group == "group" && body["type"] != "fansite" { "official" } else { "fansite" };
        let (mut accounts, mut bad) = (vec![], vec![]);
        let sent = text(&body["text"]);
        for item in sent.split(|c: char| c.is_whitespace() || c == ',' || c == ';').filter(|s| !s.is_empty()) {
            let (platform, user) = parse_account(item, fallback);
            let valid = user.chars().all(|c| c.is_alphanumeric() || "_.-".contains(c));
            if !valid || is_reserved(&user) {
                bad.push(item);
            } else {
                accounts.push((platform, user));
            }
        }
        let (added, listed) = self.engine.add_accounts(&accounts, group, kind);
        json!({"ok": true, "added": added, "skipped": listed, "bad": bad,
               "book": self.engine.lock().book_status(), "config": self.config()})
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranges() {
        assert_eq!(parse_range("bytes=0-", 10), Some(Ok((0, 9))));
        assert_eq!(parse_range("bytes=2-4", 10), Some(Ok((2, 4))));
        assert_eq!(parse_range("bytes=-3", 10), Some(Ok((7, 9))));
        assert_eq!(parse_range("bytes=5-99", 10), Some(Ok((5, 9))));
        assert_eq!(parse_range("bytes=10-", 10), Some(Err(())));
        assert_eq!(parse_range("bytes=0-", 0), Some(Err(())));
        assert_eq!(parse_range("bytes=-", 10), None);
        assert_eq!(parse_range("items=1-2", 10), None);
    }

    #[test]
    fn links_survive_encoding() {
        let path = r"C:\a b\키키 #1 100%+é.mp4";
        assert_eq!(query(&format!("/media?f={}&t=x", percent_encode(path)), "f"), path);
        assert_eq!(percent_decode("%zz%4"), "%zz%4");
    }

    #[test]
    fn accounts_from_links() {
        let parse = |t: &str| parse_account(t, "twitter");
        assert_eq!(parse("https://x.com/@abc?s=1"), ("twitter".into(), "abc".into()));
        assert_eq!(parse("https://www.tiktok.com/@a.b/video/1"), ("tiktok".into(), "a.b".into()));
        assert_eq!(parse("@name"), ("twitter".into(), "name".into()));
    }
}
