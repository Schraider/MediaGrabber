//! Settings (config.json), saved state (durum.json) and small shared helpers.
//! Both files keep the format of the Python version, so they can be used as they are.

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};

pub const PLATFORMS: [(&str, &str); 3] = [("twitter", "X / Twitter"), ("instagram", "Instagram"), ("tiktok", "TikTok")];
/// The stored values are Turkish because the interface compares them as they are.
pub const COOKIE_NONE: &str = "Yok";
pub const COOKIE_FILE: &str = "cookies.txt dosyası";
pub const COOKIE_CHOICES: [&str; 7] = [COOKIE_NONE, "firefox", "chrome", "edge", "brave", "opera", COOKIE_FILE];
const OLD_INSTAGRAM_TEMPLATE: &str = "`{date}` [{user} Instagram Update](<{url}>)";

pub fn platform_label(platform: &str) -> &'static str {
    PLATFORMS.iter().find(|(k, _)| *k == platform).map_or("?", |(_, v)| v)
}

pub fn is_platform(platform: &str) -> bool {
    PLATFORMS.iter().any(|(k, _)| *k == platform)
}

/// One value for each platform.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PerPlatform<T: Default> {
    pub twitter: T,
    pub instagram: T,
    pub tiktok: T,
}

impl<T: Default> Default for PerPlatform<T> {
    fn default() -> Self {
        Self { twitter: T::default(), instagram: T::default(), tiktok: T::default() }
    }
}

impl<T: Default> PerPlatform<T> {
    pub fn get(&self, platform: &str) -> &T {
        match platform {
            "instagram" => &self.instagram,
            "tiktok" => &self.tiktok,
            _ => &self.twitter,
        }
    }
    pub fn get_mut(&mut self, platform: &str) -> &mut T {
        match platform {
            "instagram" => &mut self.instagram,
            "tiktok" => &mut self.tiktok,
            _ => &mut self.twitter,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Cookie {
    pub mode: String,
    pub file: String,
}

impl Default for Cookie {
    fn default() -> Self {
        Self { mode: COOKIE_NONE.into(), file: String::new() }
    }
}

fn yes() -> bool {
    true
}
fn group() -> String {
    "group".into()
}
fn official() -> String {
    "official".into()
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Account {
    pub platform: String,
    pub username: String,
    #[serde(default)]
    pub display: String,
    #[serde(default = "yes")]
    pub enabled: bool,
    #[serde(default = "group")]
    pub group: String,
    #[serde(default = "official", rename = "type")]
    pub kind: String,
}

impl Account {
    pub fn id(&self) -> String {
        account_id(&self.platform, &self.username)
    }
    pub fn name(&self) -> &str {
        if self.display.is_empty() { &self.username } else { &self.display }
    }
}

pub fn account_id(platform: &str, username: &str) -> String {
    format!("{platform}:{}", username.to_lowercase())
}

pub fn default_templates() -> PerPlatform<String> {
    PerPlatform {
        twitter: "`{date}` [@{user} X Update](<{url}>)".into(),
        instagram: "`{date}` [@{user} Instagram Update](<{url}>)".into(),
        tiktok: "`{date}` [@{user} Tiktok Update](<{url}>)".into(),
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub output_dir: String,
    pub accounts: Vec<Account>,
    pub cookies: PerPlatform<Cookie>,
    pub templates: PerPlatform<String>,
    pub utc_offset: i64,
    pub max_posts: i64,
    pub photos: bool,
    pub videos: bool,
    pub twitter_retweets: bool,
    pub instagram_reels: bool,
    pub instagram_stories: bool,
    pub only_new: bool,
    pub sleep: f64,
    pub fetch_on_start: bool,
    pub auto_repeat: bool,
    pub repeat_minutes: i64,
    pub instagram_mode: String,
    pub ig_user_id: String,
    pub ig_token: String,
    pub fb_app_id: String,
    pub fb_app_secret: String,
    pub graph_version: String,
    pub language: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            output_dir: app_dir().join("indirilenler").display().to_string(),
            accounts: vec![],
            cookies: PerPlatform::default(),
            templates: default_templates(),
            utc_offset: 9,
            max_posts: 100,
            photos: true,
            videos: true,
            twitter_retweets: false,
            instagram_reels: true,
            instagram_stories: false,
            only_new: true,
            sleep: 2.0,
            fetch_on_start: true,
            auto_repeat: true,
            repeat_minutes: 30,
            instagram_mode: "api".into(),
            ig_user_id: String::new(),
            ig_token: String::new(),
            fb_app_id: String::new(),
            fb_app_secret: String::new(),
            graph_version: String::new(),
            language: "en".into(),
        }
    }
}

impl Config {
    pub fn load() -> Self {
        let mut cfg: Config = merge(load_json(&config_file()), false);
        let defaults = default_templates();
        for (p, _) in PLATFORMS {
            if cfg.templates.get(p).is_empty() {
                *cfg.templates.get_mut(p) = defaults.get(p).clone();
            }
        }
        if cfg.templates.instagram == OLD_INSTAGRAM_TEMPLATE {
            cfg.templates.instagram = defaults.instagram;
        }
        for a in &mut cfg.accounts {
            if a.display.is_empty() {
                a.display = a.username.clone();
            }
        }
        cfg
    }

    pub fn save(&self) {
        save_json(&config_file(), &json!(self));
    }
}

/// What is remembered about one account (marks, last post...).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Info {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    pub seen: bool,
    pub manual_b: bool,
    pub bubble_posts: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_post: Option<f64>,
    pub stale: bool,
    pub check_ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub checked_at: Option<f64>,
}

impl Info {
    pub fn is_fansite(&self) -> bool {
        self.kind.as_deref() == Some("fansite")
    }
}

/// A change made in the app that still has to be written into accounts.xlsx.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PendingOp {
    pub op: String,
    pub platform: String,
    pub username: String,
    #[serde(default = "group")]
    pub group: String,
    #[serde(default = "official", rename = "type")]
    pub kind: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct AppState {
    pub copied: Vec<String>,
    pub event_names: BTreeMap<String, String>,
    pub name_history: Vec<String>,
    pub manual_dates: BTreeMap<String, String>,
    pub not_bubble: Vec<String>,
    pub accounts: BTreeMap<String, Info>,
    pub pending_ops: Vec<PendingOp>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl AppState {
    pub fn load() -> Self {
        merge(load_json(&state_file()), true)
    }
    pub fn save(&self) {
        save_json(&state_file(), &json!(self));
    }
}

/// Puts saved values over the defaults, one by one: a single broken value
/// falls back to its default instead of losing the whole file.
fn merge<T: Default + Serialize + DeserializeOwned>(data: Option<Value>, keep_unknown: bool) -> T {
    let mut all = json!(T::default());
    if let (Some(Value::Object(data)), Some(target)) = (data, all.as_object().cloned()) {
        let mut target = target;
        for (key, value) in data {
            if !keep_unknown && !target.contains_key(&key) {
                continue;
            }
            let old = target.insert(key.clone(), value);
            if serde_json::from_value::<T>(Value::Object(target.clone())).is_err() {
                match old {
                    Some(old) => target.insert(key, old),
                    None => target.remove(&key),
                };
            }
        }
        all = Value::Object(target);
    }
    serde_json::from_value(all).unwrap_or_default()
}

// --------------------------------------------------------------------------- files

/// The folder of the exe: settings, downloads and accounts.xlsx live next to it.
/// `--data <folder>` (first use wins) changes it, which the tests rely on.
pub fn app_dir() -> PathBuf {
    static DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    DIR.get_or_init(|| {
        let args: Vec<String> = std::env::args().collect();
        if let Some(i) = args.iter().position(|a| a == "--data")
            && let Some(dir) = args.get(i + 1)
        {
            return PathBuf::from(dir);
        }
        std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf)).unwrap_or_default()
    })
    .clone()
}

pub fn config_file() -> PathBuf {
    app_dir().join("config.json")
}
pub fn state_file() -> PathBuf {
    app_dir().join("durum.json")
}
pub fn archive_file() -> PathBuf {
    app_dir().join("indirilenler.sqlite3")
}
pub fn accounts_file() -> PathBuf {
    app_dir().join("accounts.xlsx")
}
pub fn server_file() -> PathBuf {
    app_dir().join(".sunucu.json")
}

pub fn load_json(path: &Path) -> Option<Value> {
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()
}

/// Writes aside and swaps, so a crash can't leave a half-written file.
pub fn save_json(path: &Path, data: &Value) {
    let text = serde_json::to_string_pretty(data).unwrap_or_default();
    let tmp = path.with_file_name(format!("{}.tmp", path.file_name().unwrap_or_default().to_string_lossy()));
    if std::fs::write(&tmp, &text).and_then(|_| std::fs::rename(&tmp, path)).is_err() {
        let _ = std::fs::write(path, &text);
        let _ = std::fs::remove_file(&tmp);
    }
}

// --------------------------------------------------------------------------- helpers

pub fn now() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64())
}

/// Locks even if another thread panicked while holding the lock.
pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Replaces `{name}` with its value in one pass; unknown names stay as they are.
pub fn fill(template: &str, vars: &[(&str, &str)]) -> String {
    let mut out = String::with_capacity(template.len() + 64);
    let mut rest = template;
    while let Some(i) = rest.find('{') {
        out.push_str(&rest[..i]);
        rest = &rest[i + 1..];
        match vars.iter().find(|(k, _)| rest.strip_prefix(k).is_some_and(|r| r.starts_with('}'))) {
            Some((k, v)) => {
                out.push_str(v);
                rest = &rest[k.len() + 1..];
            }
            None => out.push('{'),
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fill_replaces_only_known_names() {
        assert_eq!(fill("`{date}` {x} {user}{", &[("date", "26{user}"), ("user", "a")]), "`26{user}` {x} a{");
    }

    #[test]
    fn broken_values_fall_back_one_by_one() {
        let c: Config = merge(Some(json!({"max_posts": "abc", "sleep": 3, "unknown": 1, "language": "tr"})), false);
        assert_eq!((c.max_posts, c.sleep, c.language.as_str()), (100, 3.0, "tr"));
        let s: AppState = merge(Some(json!({"copied": 5, "later": [1], "not_bubble": ["a"]})), true);
        assert!(s.copied.is_empty() && s.not_bubble == ["a"] && s.extra["later"] == json!([1]));
    }
}
