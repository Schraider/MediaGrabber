//! Downloaded posts: reads the .meta files written next to the media files.

use crate::config::{Config, default_templates, fill, is_platform, load_json, platform_label};
use chrono::{DateTime, FixedOffset, NaiveDateTime, Utc};
use serde_json::Value;
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

pub const IMAGE_EXTS: [&str; 6] = ["jpg", "jpeg", "png", "webp", "gif", "heic"];
pub const VIDEO_EXTS: [&str; 5] = ["mp4", "mov", "webm", "m4v", "mkv"];

#[derive(Clone, Debug)]
pub struct Post {
    pub key: String,
    pub platform: String,
    pub account: String,
    pub date: Option<DateTime<Utc>>,
    pub url: String,
    pub caption: String,
    pub files: Vec<String>,
    pub has_video: bool,
}

/// One media file and the post it belongs to.
#[derive(Clone)]
pub struct Record {
    platform: String,
    account: String,
    post_id: String,
    date: Option<DateTime<Utc>>,
    url: String,
    caption: String,
    file: String,
    num: i64,
}

pub type MetaCache = HashMap<PathBuf, (SystemTime, Option<Record>)>;

pub fn is_video(file: &str) -> bool {
    let ext = file.rsplit('.').next().unwrap_or_default().to_lowercase();
    VIDEO_EXTS.contains(&ext.as_str())
}

pub fn time_zone(cfg: &Config) -> FixedOffset {
    FixedOffset::east_opt(cfg.utc_offset.clamp(-12, 14) as i32 * 3600)
        .unwrap_or_else(|| FixedOffset::east_opt(0).unwrap())
}

/// gallery-dl dates are UTC: a timestamp or "2026-12-25 10:20:30".
fn parse_date(value: Option<&Value>) -> Option<DateTime<Utc>> {
    let value = value?;
    if let Some(n) = value.as_f64() {
        return DateTime::from_timestamp(n as i64, 0);
    }
    let text = value.as_str()?;
    if !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit()) {
        return DateTime::from_timestamp(text.parse().ok()?, 0);
    }
    let text: String = text.chars().take(19).collect();
    ["%Y-%m-%d %H:%M:%S", "%Y-%m-%dT%H:%M:%S"]
        .iter()
        .find_map(|f| NaiveDateTime::parse_from_str(&text, f).ok())
        .map(|d| d.and_utc())
}

/// Text of a field; empty strings, zeros and nulls count as missing.
fn text(d: &Value, key: &str) -> Option<String> {
    match d.get(key)? {
        Value::String(s) if !s.is_empty() => Some(s.clone()),
        Value::Number(n) if n.as_f64() != Some(0.0) => Some(n.to_string()),
        _ => None,
    }
}

fn parse_meta(meta: &Path) -> Option<Record> {
    let d = load_json(meta)?;
    let platform = d.get("category")?.as_str()?.to_string();
    let field = |key: &str| d.get(key).and_then(Value::as_str).unwrap_or_default();
    if !is_platform(&platform) || matches!(field("subcategory"), "avatar" | "background") || field("type") == "avatar" {
        return None;
    }
    let dir = meta.parent()?.parent()?;
    let folder = dir.file_name()?.to_string_lossy().into_owned();
    let file = dir.join(meta.file_name()?.to_str()?.strip_suffix(".json")?);

    let (post_id, url, caption, account);
    match platform.as_str() {
        "twitter" => {
            post_id = text(&d, "tweet_id")?;
            let author = d.get("author").and_then(|a| text(a, "name")).unwrap_or_else(|| folder.clone());
            url = format!("https://x.com/{author}/status/{post_id}");
            caption = text(&d, "content");
            account = folder;
        }
        "instagram" => {
            post_id = text(&d, "post_id").or_else(|| text(&d, "post_shortcode"))?;
            let shortcode = text(&d, "post_shortcode").or_else(|| text(&d, "shortcode"));
            url = text(&d, "post_url").unwrap_or_else(|| match shortcode {
                Some(sc) => format!("https://www.instagram.com/p/{sc}/"),
                None => format!("https://www.instagram.com/{folder}/"),
            });
            caption = text(&d, "description");
            account = text(&d, "username").unwrap_or(folder);
        }
        _ => {
            post_id = text(&d, "id")?;
            account = text(&d, "user").unwrap_or(folder);
            let kind = if field("post_type") == "image" || field("type") == "image" { "photo" } else { "video" };
            url = format!("https://www.tiktok.com/@{account}/{kind}/{post_id}");
            caption = text(&d, "desc").or_else(|| text(&d, "title"));
        }
    }
    Some(Record {
        date: parse_date(d.get("date")),
        num: d.get("num").and_then(Value::as_i64).unwrap_or(0),
        caption: caption.unwrap_or_default().trim().to_string(),
        file: file.to_string_lossy().into_owned(),
        platform,
        account,
        post_id,
        url,
    })
}

fn children(dir: &Path) -> impl Iterator<Item = PathBuf> + use<> {
    std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path())
}

/// Links of the Instagram posts whose video is only there in two pieces, picture and sound
/// ("ID.fdash-1v.mp4" and "ID.fdash-2a.m4a"): version 3.0.0 left them so without ffmpeg.
pub fn split_videos(output_dir: &Path) -> Vec<String> {
    let mut links = BTreeSet::new();
    for dir in children(&output_dir.join("instagram")) {
        let ids: BTreeSet<String> = children(&dir)
            .filter_map(|f| Some(f.file_name()?.to_str()?.split_once(".fdash-")?.0.to_string()))
            .filter(|id| !VIDEO_EXTS.iter().any(|e| dir.join(format!("{id}.{e}")).is_file()))
            .collect();
        let link = |id: &String| {
            let metas = VIDEO_EXTS.iter().filter_map(|e| load_json(&dir.join(".meta").join(format!("{id}.{e}.json"))));
            metas.filter_map(|d| text(&d, "post_url")).next()
        };
        // stories are gone after a day
        links.extend(ids.iter().filter_map(link).filter(|l| l.contains("/p/") || l.contains("/reel/")));
    }
    links.into_iter().collect()
}

/// All the posts in the download folder, newest first.
pub fn scan_posts(output_dir: &Path, cache: &mut MetaCache) -> Vec<Post> {
    let mut posts: Vec<(Post, Vec<(i64, String)>)> = vec![];
    let mut index: HashMap<String, usize> = HashMap::new();
    let metas = children(output_dir).flat_map(|p| children(&p)).flat_map(|user| children(&user.join(".meta")));
    for meta in metas.filter(|m| m.extension().is_some_and(|e| e == "json")) {
        let Ok(modified) = meta.metadata().and_then(|m| m.modified()) else { continue };
        let record = match cache.get(&meta) {
            Some((time, record)) if *time == modified => record.clone(),
            _ => {
                let record = parse_meta(&meta);
                cache.insert(meta, (modified, record.clone()));
                record
            }
        };
        let Some(r) = record.filter(|r| Path::new(&r.file).is_file()) else { continue };
        let key = format!("{}:{}", r.platform, r.post_id);
        let at = *index.entry(key.clone()).or_insert_with(|| {
            let post = Post {
                key,
                platform: r.platform,
                account: r.account,
                date: r.date,
                url: r.url,
                caption: r.caption,
                files: vec![],
                has_video: false,
            };
            posts.push((post, vec![]));
            posts.len() - 1
        });
        posts[at].1.push((r.num, r.file));
    }
    let mut result: Vec<Post> = posts
        .into_iter()
        .map(|(mut post, mut files)| {
            files.sort();
            post.files = files.into_iter().map(|(_, f)| f).collect();
            post.has_video = post.files.iter().any(|f| is_video(f));
            post
        })
        .collect();
    result.sort_by_key(|post| std::cmp::Reverse(post.date));
    result
}

/// (publication date, ready-to-share text) of an official post.
pub fn post_text(cfg: &Config, post: &Post, display: &str) -> (String, String) {
    let date = post
        .date
        .map_or_else(|| "??????".to_string(), |d| d.with_timezone(&time_zone(cfg)).format("%y%m%d").to_string());
    let defaults = default_templates();
    let saved = cfg.templates.get(&post.platform);
    let template = if saved.is_empty() { defaults.get(&post.platform) } else { saved };
    let text = fill(
        template,
        &[("date", &date), ("user", display), ("url", &post.url), ("platform", platform_label(&post.platform))],
    );
    (date, text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_videos_in_two_pieces() {
        let root = std::env::temp_dir().join(format!("mediagrabber-split-{}", std::process::id()));
        let meta = root.join("instagram").join("a").join(".meta");
        std::fs::create_dir_all(&meta).unwrap();
        let file = |name: &str| std::fs::write(meta.parent().unwrap().join(name), "").unwrap();
        for (id, kind) in [("1", "p/A"), ("2", "reel/B"), ("3", "p/C"), ("4", "stories/a")] {
            let link = format!(r#"{{"post_url": "https://www.instagram.com/{kind}/"}}"#);
            std::fs::write(meta.join(format!("{id}.mp4.json")), link).unwrap();
        }
        file("1.fdash-10v.mp4");
        file("1.fdash-11a.m4a");
        file("2.mp4"); // complete, its pieces were left behind
        file("2.fdash-20v.mp4");
        file("4.fdash-40v.mp4"); // 3 was deleted by the user, 4 is a story
        let found = split_videos(&root);
        std::fs::remove_dir_all(&root).unwrap();
        assert_eq!(found, ["https://www.instagram.com/p/A/"]);
    }
}
