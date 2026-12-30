//! Web requests: file downloads, the Instagram Graph API and the gallery-dl tool itself.

use crate::config::{Config, app_dir, load_json, now, save_json};
use chrono::{DateTime, Utc};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::ffi::OsString;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::Duration;
use ureq::Agent;
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

const GRAPH_URL: &str = "https://graph.facebook.com";
const TOOL_RELEASE: &str = "https://codeberg.org/api/v1/repos/mikf/gallery-dl/releases/latest";
const TOOL_CHECK_SECONDS: f64 = 24.0 * 3600.0;

static AGENT: LazyLock<Agent> = LazyLock::new(|| {
    Agent::config_builder()
        .tls_config(
            TlsConfig::builder().provider(TlsProvider::NativeTls).root_certs(RootCerts::PlatformVerifier).build(),
        )
        .http_status_as_error(false)
        .user_agent("Mozilla/5.0")
        .timeout_connect(Some(Duration::from_secs(20)))
        .timeout_recv_response(Some(Duration::from_secs(60)))
        .timeout_recv_body(Some(Duration::from_secs(1800)))
        .build()
        .into()
});

/// Downloads next to the target first, so a broken download never looks finished.
pub fn download_file(url: &str, dest: &Path, stop: &dyn Fn() -> bool) -> Result<(), String> {
    let part = dest.with_file_name(format!("{}.part", dest.file_name().unwrap_or_default().to_string_lossy()));
    let run = || -> Result<(), String> {
        let response = AGENT.get(url).call().map_err(|e| e.to_string())?;
        if !response.status().is_success() {
            return Err(format!("HTTP {}", response.status().as_u16()));
        }
        let mut reader = response.into_body().into_reader();
        let mut file = std::fs::File::create(&part).map_err(|e| e.to_string())?;
        let mut buffer = vec![0u8; 1 << 16];
        loop {
            if stop() {
                return Err("stopped".into());
            }
            match reader.read(&mut buffer).map_err(|e| e.to_string())? {
                0 => break,
                n => file.write_all(&buffer[..n]).map_err(|e| e.to_string())?,
            }
        }
        drop(file);
        std::fs::rename(&part, dest).map_err(|e| e.to_string())
    };
    let result = run();
    if result.is_err() {
        let _ = std::fs::remove_file(&part);
    }
    result
}

fn get_json(url: &str) -> Result<Value, String> {
    let mut response = AGENT.get(url).call().map_err(|e| e.to_string())?;
    if !response.status().is_success() {
        return Err(format!("HTTP {}", response.status().as_u16()));
    }
    response.body_mut().read_json().map_err(|e| e.to_string())
}

// --------------------------------------------------------------------------- gallery-dl

fn tool_path() -> PathBuf {
    app_dir().join("tools").join("gallery-dl.exe")
}

/// The gallery-dl to run: the app's own copy, or else one found on the PATH.
pub fn find_tool() -> Option<PathBuf> {
    find_program("gallery-dl.exe")
}

/// ffmpeg is optional: Instagram videos get their best quality with it.
pub fn find_ffmpeg() -> Option<PathBuf> {
    find_program("ffmpeg.exe")
}

/// The app's `tools` folder, then the PATH.
pub fn tool_search_path() -> OsString {
    let path = std::env::var_os("PATH").unwrap_or_default();
    let dirs = std::iter::once(app_dir().join("tools")).chain(std::env::split_paths(&path));
    std::env::join_paths(dirs).unwrap_or(path)
}

fn find_program(name: &str) -> Option<PathBuf> {
    std::env::split_paths(&tool_search_path()).map(|dir| dir.join(name)).find(|p| p.is_file())
}

/// True when there is no tool yet or the last look for a new version is a day old.
pub fn tool_check_due() -> bool {
    let checked = load_json(&tool_path().with_extension("json")).and_then(|v| v["checked"].as_f64()).unwrap_or(0.0);
    !tool_path().is_file() || (now() - checked).abs() > TOOL_CHECK_SECONDS
}

/// Installs or updates the app's own gallery-dl.exe from its official release page
/// and checks it against the published SHA-256 sum. Returns the version if it changed.
pub fn update_tool(stop: &dyn Fn() -> bool) -> Result<Option<String>, String> {
    let (exe, info) = (tool_path(), tool_path().with_extension("json"));
    let release = get_json(TOOL_RELEASE)?;
    let version = release["tag_name"].as_str().unwrap_or_default().to_string();
    let remember = || save_json(&info, &json!({"version": version, "checked": now()}));
    if exe.is_file() && load_json(&info).is_some_and(|v| v["version"] == json!(version)) {
        remember();
        return Ok(None);
    }
    let link = |name: &str| {
        let assets = release["assets"].as_array()?;
        assets.iter().find(|a| a["name"] == name)?["browser_download_url"].as_str().map(str::to_string)
    };
    let (Some(url), Some(sums)) = (link("gallery-dl.exe"), link("SHA256SUMS")) else {
        return Err(format!("no Windows file in release {version}"));
    };
    std::fs::create_dir_all(exe.with_file_name("")).map_err(|e| e.to_string())?;
    let sums =
        AGENT.get(&sums).call().map_err(|e| e.to_string())?.body_mut().read_to_string().map_err(|e| e.to_string())?;
    let expected = sums
        .lines()
        .filter_map(|l| l.split_once(char::is_whitespace))
        .find(|(_, name)| name.trim().trim_start_matches('*') == "gallery-dl.exe")
        .map(|(sum, _)| sum.to_lowercase())
        .ok_or("no checksum for gallery-dl.exe")?;

    let new = exe.with_file_name("gallery-dl.new.exe");
    download_file(&url, &new, stop)?;
    let actual: String = std::fs::read(&new)
        .map(|bytes| Sha256::digest(&bytes).iter().map(|b| format!("{b:02x}")).collect())
        .map_err(|e| e.to_string())?;
    if actual != expected {
        let _ = std::fs::remove_file(&new);
        return Err("the downloaded file does not match its checksum".into());
    }
    std::fs::rename(&new, &exe).map_err(|e| e.to_string())?;
    remember();
    Ok(Some(version))
}

// --------------------------------------------------------------------------- Instagram Graph API

pub enum GraphError {
    /// The token is invalid or expired.
    Token(String),
    Connection(String),
    Other(String),
}

fn graph_get(path: &str, params: &[(&str, &str)], version: &str) -> Result<Value, GraphError> {
    let version = version.trim_matches('/');
    let base = if version.is_empty() { GRAPH_URL.to_string() } else { format!("{GRAPH_URL}/{version}") };
    let mut response = AGENT
        .get(format!("{base}/{path}"))
        .query_pairs(params.iter().copied())
        .call()
        .map_err(|e| GraphError::Connection(e.to_string()))?;
    let status = response.status();
    let data: Value = response.body_mut().read_json().unwrap_or(Value::Null);
    if status.is_success() {
        return Ok(data);
    }
    let error = &data["error"];
    let message = error["message"].as_str().map_or_else(|| format!("HTTP {}", status.as_u16()), str::to_string);
    Err(if error["code"] == 190 { GraphError::Token(message) } else { GraphError::Other(message) })
}

pub struct MediaPage {
    pub username: String,
    pub items: Vec<Value>,
    pub next: Option<String>,
}

/// Posts of another business/creator account (Business Discovery).
pub fn ig_media(cfg: &Config, username: &str, after: Option<&str>, limit: u32) -> Result<MediaPage, GraphError> {
    let page = after.map(|a| format!(".after({a})")).unwrap_or_default();
    let fields = format!(
        "business_discovery.username({username}){{username,media{page}.limit({limit}){{id,caption,media_type,\
         media_product_type,media_url,permalink,timestamp,children{{media_type,media_url}}}}}}"
    );
    let data = graph_get(&cfg.ig_user_id, &[("fields", &fields), ("access_token", &cfg.ig_token)], &cfg.graph_version)?;
    let found = &data["business_discovery"];
    let paging = &found["media"]["paging"];
    Ok(MediaPage {
        username: found["username"].as_str().unwrap_or(username).to_string(),
        items: found["media"]["data"].as_array().cloned().unwrap_or_default(),
        next: paging["next"].is_string().then(|| paging["cursors"]["after"].as_str().map(str::to_string)).flatten(),
    })
}

/// The Instagram business account linked to the token: (page name, id, username).
pub fn ig_find_account(token: &str, version: &str) -> Result<Option<(Value, Value, Value)>, GraphError> {
    let params =
        [("fields", "name,instagram_business_account{id,username}"), ("access_token", token), ("limit", "100")];
    let data = graph_get("me/accounts", &params, version)?;
    let pages = data["data"].as_array().cloned().unwrap_or_default();
    Ok(pages.into_iter().find(|p| p["instagram_business_account"].is_object()).map(|p| {
        let account = &p["instagram_business_account"];
        (p["name"].clone(), account["id"].clone(), account["username"].clone())
    }))
}

/// Exchanges a token for a 60-day one: (token, seconds).
pub fn ig_extend_token(
    id: &str,
    secret: &str,
    token: &str,
    version: &str,
) -> Result<(String, Option<i64>), GraphError> {
    let params = [
        ("grant_type", "fb_exchange_token"),
        ("client_id", id),
        ("client_secret", secret),
        ("fb_exchange_token", token),
    ];
    let data = graph_get("oauth/access_token", &params, version)?;
    match data["access_token"].as_str() {
        Some(t) => Ok((t.to_string(), data["expires_in"].as_i64())),
        None => Err(GraphError::Other("no access_token in the answer".into())),
    }
}

/// "2025-05-23T06:32:07+0000" -> "2025-05-23 06:32:07" (UTC)
pub fn ig_timestamp(value: &Value) -> Option<String> {
    let date = DateTime::parse_from_str(value.as_str()?, "%Y-%m-%dT%H:%M:%S%z").ok()?;
    Some(date.with_timezone(&Utc).format("%Y-%m-%d %H:%M:%S").to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timestamps_become_utc() {
        assert_eq!(ig_timestamp(&json!("2025-05-23T06:32:07+0900")).as_deref(), Some("2025-05-22 21:32:07"));
        assert_eq!(ig_timestamp(&json!("yesterday")), None);
        assert_eq!(ig_timestamp(&Value::Null), None);
    }
}
