//! The engine: settings, account list, posts, downloads and the repeat timer.
//!
//! Lock order: `book` or `scan` first, then `inner`. `inner` is never held while
//! a file is downloaded or accounts.xlsx is read.

use crate::accounts_book::{AccountBook, Entry, Marks, Signature, apply_ops};
use crate::config::*;
use crate::fansite;
use crate::i18n::tr;
use crate::net::{self, GraphError};
use crate::posts::{self, IMAGE_EXTS, MetaCache, Post, VIDEO_EXTS, is_video};
use crate::win::{CREATE_NO_WINDOW, Job};
use chrono::{Local, NaiveDate};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet, VecDeque};
use std::io::{BufRead, BufReader, Read};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::{Duration, Instant};

const INACTIVE_SECONDS: f64 = 15.0 * 86400.0;
const LOG_LINES: usize = 3000;

/// What the text of a post says. Kept until the text or its date changes.
struct Analysis {
    caption: String,
    posted: NaiveDate,
    member: &'static str,
    date: Option<String>,
    bubble: bool,
    names: Vec<String>,
}

struct Class {
    tab: String,
    kind: &'static str,
    text: Option<String>,
    date1: Option<String>,
    manual_date: bool,
    trigger: bool,
}

type MarkState = Vec<(String, bool, bool)>;

pub struct Inner {
    pub cfg: Config,
    state: AppState,
    copied: HashSet<String>,
    log: VecDeque<(u64, &'static str, String)>,
    log_seq: u64,
    pub status: String,
    pub running: bool,
    pub progress: [usize; 2],
    pub next_run: Option<f64>,
    posts: Arc<Vec<Post>>,
    posts_by_account: HashMap<String, Vec<usize>>,
    pub posts_version: u64,
    pub accounts_version: u64,
    analysis: HashMap<String, Analysis>,
    book_state: &'static str, // "ok" | "locked" | "error"
    book_marks: Option<MarkState>,
    book_messages: HashSet<String>,
}

#[derive(Default)]
struct RunResult {
    files: usize,
    had_error: bool,
    /// The account could not be read (a single bad file doesn't count).
    extract_failed: bool,
    /// At least one post file was seen, new or already downloaded.
    listed: bool,
}

pub struct Engine {
    inner: Mutex<Inner>,
    scan: Mutex<MetaCache>,
    book: Mutex<(AccountBook, Signature)>,
    book_enabled: AtomicBool,
    stop_flag: AtomicBool,
    split_videos_checked: AtomicBool,
    job: Mutex<Option<Arc<Job>>>,
}

// =========================================================================== state behind the lock

impl Inner {
    pub fn t(&self, key: &str, vars: &[(&str, &str)]) -> String {
        tr(&self.cfg.language, key, vars)
    }

    pub fn add_log(&mut self, kind: &'static str, text: String) {
        self.log_seq += 1;
        self.log.push_back((self.log_seq, kind, text));
        if self.log.len() > LOG_LINES {
            self.log.pop_front();
        }
    }

    fn log_once(&mut self, kind: &'static str, text: String) {
        if self.book_messages.insert(text.clone()) {
            self.add_log(kind, text);
        }
    }

    pub fn logs_since(&self, seq: u64) -> Vec<Value> {
        let lines = self.log.iter().filter(|(s, _, _)| *s > seq);
        lines.map(|(s, k, t)| json!({"seq": s, "kind": k, "text": t})).collect()
    }

    pub fn book_status(&self) -> Value {
        json!({"state": self.book_state, "pending": self.state.pending_ops.len()})
    }

    fn info(&mut self, key: &str) -> &mut Info {
        self.state.accounts.entry(key.to_string()).or_default()
    }

    fn display_name(&self, platform: &str, account: &str) -> String {
        let key = account_id(platform, account);
        self.cfg.accounts.iter().find(|a| a.id() == key).map_or(account, |a| a.name()).to_string()
    }

    pub fn find_account(&self, key: &str) -> Option<&Account> {
        self.cfg.accounts.iter().find(|a| a.id() == key)
    }

    /// Replaces the account list, keeping display names and on/off switches.
    fn set_accounts(&mut self, entries: &[Entry]) {
        let old: HashMap<String, Account> = self.cfg.accounts.iter().map(|a| (a.id(), a.clone())).collect();
        let mut new = vec![];
        for e in entries {
            let key = e.id();
            let prev = old.get(&key);
            let info = self.info(&key);
            let display = prev
                .map(|p| p.display.clone())
                .filter(|d| !d.is_empty())
                .or_else(|| info.display.clone().filter(|d| !d.is_empty()))
                .unwrap_or_else(|| e.username.clone());
            let enabled = prev.map(|p| p.enabled).or(info.enabled).unwrap_or(true);
            info.group = Some(e.group.clone());
            info.kind = Some(e.kind.clone());
            info.display = Some(display.clone());
            info.enabled = Some(enabled);
            new.push(Account {
                platform: e.platform.clone(),
                username: e.username.clone(),
                display,
                enabled,
                group: e.group.clone(),
                kind: e.kind.clone(),
            });
        }
        if new != self.cfg.accounts {
            self.cfg.accounts = new;
            self.cfg.save();
            self.accounts_version += 1;
            self.posts_version += 1;
            self.update_from_posts();
        }
    }

    pub fn update_account(&mut self, key: &str, display: Option<&str>, enabled: Option<bool>) -> bool {
        let Some(account) = self.cfg.accounts.iter_mut().find(|a| a.id() == key) else { return false };
        if let Some(display) = display {
            let display = display.trim();
            account.display = if display.is_empty() { account.username.clone() } else { display.to_string() };
        }
        if let Some(enabled) = enabled {
            account.enabled = enabled;
        }
        let (display, enabled) = (account.display.clone(), account.enabled);
        let info = self.info(key);
        info.display = Some(display);
        info.enabled = Some(enabled);
        self.cfg.save();
        self.state.save();
        self.accounts_version += 1;
        self.posts_version += 1;
        true
    }

    // ----------------------------------------------------------------------- marks

    fn has_b(&self, key: &str) -> bool {
        let Some(info) = self.state.accounts.get(key).filter(|i| i.is_fansite()) else { return false };
        info.manual_b || info.bubble_posts.iter().any(|k| !self.state.not_bubble.contains(k))
    }

    /// Pale red when a successful check found no post in the last 15 days.
    /// A failed check, a paused account or a closed app never add the mark.
    fn update_stale(info: &mut Info) {
        match info.last_post.filter(|t| *t > 0.0) {
            Some(last) if now() - last >= INACTIVE_SECONDS => {
                if info.check_ok && info.checked_at.unwrap_or(0.0) - last >= INACTIVE_SECONDS {
                    info.stale = true;
                }
            }
            _ => info.stale = false,
        }
    }

    fn mark_state(&self) -> MarkState {
        let stale = |k: &str| self.state.accounts.get(k).is_some_and(|i| i.stale);
        self.cfg.accounts.iter().map(|a| a.id()).map(|k| (k.clone(), self.has_b(&k), stale(&k))).collect()
    }

    fn marks_for(&mut self, entries: &[Entry]) -> Marks {
        let mut marks = Marks::new();
        for e in entries {
            let key = e.id();
            let info = self.info(&key);
            if !info.seen {
                info.seen = true;
                info.manual_b = e.excel_b; // keep a "b" that was already in the file
            }
            info.group = Some(e.group.clone());
            info.kind = Some(e.kind.clone());
            self.collect_from_posts(&key);
            let stale = self.info(&key).stale;
            marks.insert(key.clone(), (self.has_b(&key), stale));
        }
        marks
    }

    /// Newest post and bubble posts of one account.
    fn collect_from_posts(&mut self, key: &str) {
        let posts = self.posts.clone();
        for at in self.posts_by_account.get(key).cloned().unwrap_or_default() {
            let post = &posts[at];
            let bubble = self.analyse(post).bubble;
            let info = self.info(key);
            if let Some(date) = post.date {
                info.last_post = Some(info.last_post.unwrap_or(0.0).max(date.timestamp() as f64));
            }
            if bubble && info.is_fansite() && !info.bubble_posts.contains(&post.key) {
                info.bubble_posts.push(post.key.clone());
            }
        }
        Self::update_stale(self.info(key));
    }

    fn update_from_posts(&mut self) {
        let before = self.state.accounts.clone();
        for a in self.cfg.accounts.clone() {
            let key = a.id();
            let info = self.info(&key);
            info.group.get_or_insert(a.group);
            info.kind.get_or_insert(a.kind);
            self.collect_from_posts(&key);
        }
        if self.state.accounts != before {
            self.state.save();
        }
    }

    // ----------------------------------------------------------------------- posts

    fn posted(&self, post: &Post) -> NaiveDate {
        match post.date {
            Some(d) => d.with_timezone(&posts::time_zone(&self.cfg)).date_naive(),
            None => Local::now().date_naive(),
        }
    }

    fn analyse(&mut self, post: &Post) -> &Analysis {
        let posted = self.posted(post);
        let fresh = self.analysis.get(&post.key).is_some_and(|a| a.posted == posted && a.caption == post.caption);
        if !fresh {
            let found = Analysis {
                caption: post.caption.clone(),
                posted,
                member: fansite::detect_member(&post.caption),
                date: fansite::detect_date(&post.caption, posted),
                bubble: fansite::has_bubble(&post.caption),
                names: fansite::name_candidates(&post.caption),
            };
            self.analysis.insert(post.key.clone(), found);
        }
        &self.analysis[&post.key]
    }

    /// Tab and kind of a post. `text` is None for official accounts (they use the templates).
    fn classify(&mut self, post: &Post) -> Class {
        let (member, found_date, trigger) = {
            let a = self.analyse(post);
            (a.member, a.date.clone(), a.bubble)
        };
        let info = self.state.accounts.get(&account_id(&post.platform, &post.account));
        let group = info.and_then(|i| i.group.clone()).unwrap_or_else(|| "group".into());
        let tab = if group == "group" { member.to_string() } else { group };
        if !info.is_some_and(Info::is_fansite) {
            return Class { tab, kind: "official", text: None, date1: None, manual_date: false, trigger: false };
        }
        let manual = self.state.manual_dates.get(&post.key).cloned();
        let manual_date = manual.is_some();
        let date1 = manual.or(found_date);
        let (kind, text) = if trigger && !self.state.not_bubble.contains(&post.key) {
            ("bubble", fansite::bubble_text(date1.as_deref()))
        } else {
            let name = date1.as_ref().and_then(|d| self.state.event_names.get(d));
            ("fansite", fansite::fansite_text(date1.as_deref(), name.map(String::as_str), &post.url))
        };
        Class { tab, kind, text: Some(text), date1, manual_date, trigger }
    }

    pub fn serialize_posts(&mut self, media_url: &dyn Fn(&str) -> String) -> Vec<Value> {
        let posts = self.posts.clone();
        let serialize = |p: &Post| {
            let display = self.display_name(&p.platform, &p.account);
            let (date, text) = posts::post_text(&self.cfg, p, &display);
            let c = self.classify(p);
            let files: Vec<Value> = p
                .files
                .iter()
                .map(|f| json!({"src": media_url(f), "type": if is_video(f) { "video" } else { "image" }}))
                .collect();
            json!({
                "key": p.key, "platform": p.platform, "account": p.account, "display": display, "date": date,
                "ts": p.date.map_or(0, |d| d.timestamp()), "url": p.url, "caption": p.caption,
                "text": c.text.unwrap_or(text), "tab": c.tab, "kind": c.kind, "date1": c.date1,
                "manual_date": c.manual_date, "trigger": c.trigger, "has_video": p.has_video,
                "copied": self.copied.contains(&p.key), "files": files,
            })
        };
        posts.iter().map(serialize).collect()
    }

    /// The dates seen in FanSite posts, with their Event Name or suggestions.
    pub fn events(&mut self) -> Value {
        let posts = self.posts.clone();
        let mut dates: std::collections::BTreeMap<String, (Vec<&str>, HashSet<String>)> = Default::default();
        let mut undated = 0;
        for post in posts.iter() {
            let c = self.classify(post);
            if c.kind != "fansite" {
                continue;
            }
            match c.date1 {
                None => undated += 1,
                Some(day) => {
                    let (keys, tabs) = dates.entry(day).or_default();
                    keys.push(&post.key);
                    tabs.insert(c.tab);
                }
            }
        }
        let items: Vec<Value> = dates
            .iter()
            .rev()
            .map(|(day, (keys, tabs))| {
                let name = self.state.event_names.get(day).map_or("", String::as_str);
                // a named date collects no more suggestions
                let suggestions = if name.is_empty() {
                    fansite::suggest_names(keys.iter().filter_map(|k| self.analysis.get(*k)).map(|a| &a.names))
                } else {
                    vec![]
                };
                let tabs: Vec<&str> = fansite::GROUPS.iter().map(|(g, _)| *g).filter(|g| tabs.contains(*g)).collect();
                json!({"date": day, "name": name, "count": keys.len(), "tabs": tabs, "suggestions": suggestions})
            })
            .collect();
        let history: Vec<&String> = self.state.name_history.iter().take(10).collect();
        json!({"items": items, "history": history, "undated": undated})
    }

    pub fn find_post(&self, key: &str) -> Option<Post> {
        self.posts.iter().find(|p| p.key == key).cloned()
    }

    fn changed(&mut self) {
        self.state.save();
        self.posts_version += 1;
    }

    pub fn set_copied(&mut self, key: &str, value: bool) {
        if value {
            self.copied.insert(key.to_string());
        } else {
            self.copied.remove(key);
        }
        self.state.copied = self.copied.iter().cloned().collect();
        self.state.copied.sort();
        self.changed();
    }

    pub fn set_event_name(&mut self, day: &str, name: &str) {
        let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
        let name: String = name.chars().take(100).collect();
        if name.is_empty() {
            self.state.event_names.remove(day);
        } else {
            self.state.event_names.insert(day.to_string(), name.clone());
            let history = &mut self.state.name_history;
            history.retain(|n| n.to_lowercase() != name.to_lowercase());
            history.insert(0, name);
            history.truncate(50);
        }
        self.changed();
    }

    /// A date typed by the user for one post; empty removes it.
    pub fn set_manual_date(&mut self, key: &str, value: &str) -> bool {
        let Some(post) = self.find_post(key) else { return false };
        if value.trim().is_empty() {
            self.state.manual_dates.remove(key);
        } else {
            let Some(day) = fansite::parse_manual_date(value, self.posted(&post)) else { return false };
            self.state.manual_dates.insert(key.to_string(), day);
        }
        self.changed();
        true
    }

    /// The "Not bubble" button (and its undo).
    pub fn set_bubble(&mut self, key: &str, is_bubble: bool) -> bool {
        let Some(post) = self.find_post(key) else { return false };
        let excluded = &mut self.state.not_bubble;
        if is_bubble {
            excluded.retain(|k| k != key);
        } else if !excluded.iter().any(|k| k == key) {
            excluded.push(key.to_string());
            let excluded = excluded.clone();
            let info = self.info(&account_id(&post.platform, &post.account));
            if info.bubble_posts.iter().all(|k| excluded.contains(k)) {
                info.manual_b = false;
            }
        }
        self.changed();
        true
    }
}

// =========================================================================== engine

impl Engine {
    pub fn new() -> Arc<Self> {
        let cfg = Config::load();
        let state = AppState::load();
        let inner = Inner {
            status: tr(&cfg.language, "ready", &[]),
            copied: state.copied.iter().cloned().collect(),
            cfg,
            state,
            log: VecDeque::new(),
            log_seq: 0,
            running: false,
            progress: [0, 0],
            next_run: None,
            posts: Arc::default(),
            posts_by_account: HashMap::new(),
            posts_version: 0,
            accounts_version: 0,
            analysis: HashMap::new(),
            book_state: "ok",
            book_marks: None,
            book_messages: HashSet::new(),
        };
        Arc::new(Self {
            inner: Mutex::new(inner),
            scan: Mutex::default(),
            book: Mutex::new((AccountBook::new(accounts_file()), None)),
            book_enabled: AtomicBool::new(false),
            stop_flag: AtomicBool::new(false),
            split_videos_checked: AtomicBool::new(false),
            job: Mutex::new(None),
        })
    }

    pub fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        lock(&self.inner)
    }

    fn stopped(&self) -> bool {
        self.stop_flag.load(Ordering::SeqCst)
    }

    fn log(&self, kind: &'static str, key: &str, vars: &[(&str, &str)]) {
        let mut inner = self.lock();
        let text = inner.t(key, vars);
        inner.add_log(kind, text);
    }

    pub fn rescan(&self) {
        let mut cache = lock(&self.scan);
        let dir = PathBuf::from(&self.lock().cfg.output_dir);
        let posts = posts::scan_posts(&dir, &mut cache);
        let mut by_account: HashMap<String, Vec<usize>> = HashMap::new();
        for (i, p) in posts.iter().enumerate() {
            by_account.entry(account_id(&p.platform, &p.account)).or_default().push(i);
        }
        let mut inner = self.lock();
        inner.posts = Arc::new(posts);
        inner.posts_by_account = by_account;
        inner.posts_version += 1;
        inner.update_from_posts();
    }

    // ----------------------------------------------------------------------- accounts.xlsx

    /// Reads (or creates) accounts.xlsx and keeps watching it.
    pub fn open_book(self: &Arc<Self>) {
        self.book_enabled.store(true, Ordering::SeqCst);
        self.sync_accounts();
        let engine = self.clone();
        thread::spawn(move || {
            loop {
                thread::sleep(Duration::from_secs(3));
                let file_changed = {
                    let book = lock(&engine.book);
                    book.0.signature() != book.1
                };
                let marks_changed = {
                    let inner = engine.lock();
                    !inner.state.pending_ops.is_empty() || Some(inner.mark_state()) != inner.book_marks
                };
                if file_changed || marks_changed {
                    engine.sync_accounts();
                }
            }
        });
    }

    /// Reads accounts.xlsx, writes queued changes and marks, updates the account list.
    pub fn sync_accounts(&self) {
        if !self.book_enabled.load(Ordering::SeqCst) {
            return;
        }
        let mut book = lock(&self.book);
        let (pending, seed) = {
            let inner = self.lock();
            (inner.state.pending_ops.clone(), inner.cfg.accounts.clone())
        };
        let signature = book.0.signature();
        let result = book.0.sync(&seed, &pending, &mut |entries| self.lock().marks_for(entries));
        let mut inner = self.lock();
        match result {
            Err(e) => {
                let entries = apply_ops(&inner.cfg.accounts, &pending);
                inner.set_accounts(&entries);
                inner.book_state = "error";
                let text = inner.t("book_error", &[("e", &e)]);
                inner.log_once("err", text);
                inner.book_marks = Some(inner.mark_state());
                book.1 = signature;
            }
            Ok(result) => {
                if !result.locked {
                    let done = pending.len().min(inner.state.pending_ops.len());
                    inner.state.pending_ops.drain(..done);
                }
                let was_locked = inner.book_state == "locked";
                inner.book_state = if result.locked { "locked" } else { "ok" };
                inner.set_accounts(&result.entries);
                inner.state.save();
                if result.locked != was_locked {
                    let (kind, key) = if result.locked { ("warn", "book_locked") } else { ("info", "book_saved") };
                    let text = inner.t(key, &[]);
                    inner.add_log(kind, text);
                }
                for (key, cells) in [("book_invalid", &result.invalid), ("book_duplicate", &result.duplicates)] {
                    for cell in cells {
                        let text = inner.t(key, &[("cell", cell)]);
                        inner.log_once("warn", text);
                    }
                }
                inner.book_marks = (!result.locked).then(|| inner.mark_state());
                book.1 = book.0.signature();
            }
        }
    }

    /// Returns (number added, names that were already listed).
    pub fn add_accounts(&self, accounts: &[(String, String)], group: &str, kind: &str) -> (usize, Vec<String>) {
        let (mut added, mut listed) = (0, vec![]);
        {
            let mut inner = self.lock();
            let mut current: HashMap<String, String> =
                inner.cfg.accounts.iter().map(|a| (a.id(), a.group.clone())).collect();
            for (platform, username) in accounts {
                let key = account_id(platform, username);
                if let Some(where_) = current.get(&key) {
                    listed.push(format!("{username} ({})", fansite::group_label(where_)));
                    continue;
                }
                current.insert(key, group.to_string());
                inner.state.pending_ops.push(PendingOp {
                    op: "add".into(),
                    platform: platform.clone(),
                    username: username.clone(),
                    group: group.into(),
                    kind: kind.into(),
                });
                added += 1;
            }
            inner.state.save();
        }
        if added > 0 {
            self.sync_accounts();
        }
        (added, listed)
    }

    pub fn delete_account(&self, key: &str) -> bool {
        {
            let mut inner = self.lock();
            let Some(a) = inner.find_account(key).cloned() else { return false };
            inner.state.pending_ops.push(PendingOp {
                op: "delete".into(),
                platform: a.platform,
                username: a.username,
                group: a.group,
                kind: a.kind,
            });
            inner.state.save();
        }
        self.sync_accounts();
        true
    }

    // ----------------------------------------------------------------------- downloads

    /// Starts a check of the given accounts, or of all the active ones.
    pub fn start(self: &Arc<Self>, accounts: Option<Vec<Account>>) -> (bool, String) {
        if accounts.is_none() {
            self.sync_accounts(); // pick up links added in accounts.xlsx
        }
        let mut inner = self.lock();
        if inner.running {
            return (false, inner.t("already_running", &[]));
        }
        let cfg = inner.cfg.clone();
        let accounts = accounts.unwrap_or_else(|| cfg.accounts.iter().filter(|a| a.enabled).cloned().collect());
        if accounts.is_empty() {
            return (false, inner.t("no_accounts", &[]));
        }
        if !cfg.photos && !cfg.videos {
            return (false, inner.t("need_media_type", &[]));
        }
        let _ = std::fs::create_dir_all(&cfg.output_dir);
        inner.next_run = None;
        inner.running = true;
        inner.progress = [0, accounts.len()];
        self.stop_flag.store(false, Ordering::SeqCst);
        let message = inner.t("started", &[]);
        drop(inner);
        let engine = self.clone();
        thread::spawn(move || engine.run_jobs(&accounts, &cfg));
        (true, message)
    }

    pub fn stop(&self) {
        self.stop_flag.store(true, Ordering::SeqCst);
        if let Some(job) = lock(&self.job).as_ref() {
            job.kill();
        }
        let mut inner = self.lock();
        inner.next_run = None;
        inner.status = inner.t(if inner.running { "stopping" } else { "auto_stopped" }, &[]);
    }

    /// Starts the automatic checks when their time comes.
    pub fn run_timer(self: &Arc<Self>) {
        let engine = self.clone();
        thread::spawn(move || {
            loop {
                thread::sleep(Duration::from_millis(500));
                let due = engine.lock().next_run.take_if(|t| *t <= now()).is_some();
                if due {
                    engine.start(None);
                }
            }
        });
    }

    fn run_jobs(self: &Arc<Self>, accounts: &[Account], cfg: &Config) {
        let (mut total, mut problems) = (0, vec![]);
        let uses_api = |a: &Account| a.platform == "instagram" && cfg.instagram_mode == "api";
        let tool = if accounts.iter().all(uses_api) { None } else { self.prepare_tool() };
        if let Some(tool) = &tool
            && accounts.iter().any(|a| a.platform == "instagram" && !uses_api(a))
        {
            total += self.repair_split_videos(tool, cfg);
        }
        for (n, acc) in accounts.iter().enumerate() {
            if self.stopped() {
                break;
            }
            let label = format!("{} / {}", platform_label(&acc.platform), acc.username);
            let had_posts = {
                let mut inner = self.lock();
                inner.status = inner.t("checking", &[("name", acc.name())]);
                inner.progress = [n, accounts.len()];
                inner.add_log("info", format!("=== {label} ==="));
                inner.info(&acc.id()).last_post.is_some_and(|t| t > 0.0)
            };
            let result = if uses_api(acc) {
                self.run_instagram_api(acc, cfg)
            } else if let Some(tool) = &tool {
                self.run_gallery_dl(
                    tool,
                    gallery_dl_args(cfg, &acc.platform, &acc.username, net::find_ffmpeg().is_some()),
                )
            } else {
                RunResult { had_error: true, extract_failed: true, ..Default::default() }
            };
            if result.had_error {
                problems.push(acc.name().to_string());
            }
            total += result.files;
            self.log("info", "new_files_for", &[("label", &label), ("n", &result.files.to_string())]);
            self.rescan();
            if !self.stopped() {
                // a check that suddenly lists nothing is treated as failed too
                let ok = !result.extract_failed && (result.listed || !had_posts);
                let mut inner = self.lock();
                let info = inner.info(&acc.id());
                info.check_ok = ok;
                if ok {
                    info.checked_at = Some(now());
                }
                Inner::update_stale(info);
                inner.state.save();
            }
        }

        let stopped = self.stopped();
        let mut inner = self.lock();
        let mut summary = inner.t("new_files", &[("n", &total.to_string())]);
        if !problems.is_empty() {
            summary += &inner.t("problems", &[("names", &problems.join(", "))]);
        }
        let suffix = if stopped { inner.t("stopped_suffix", &[]) } else { String::new() };
        let done = inner.t("finished", &[("summary", &summary)]) + &suffix;
        inner.add_log("info", done);
        inner.running = false;
        inner.progress = [accounts.len(), accounts.len()];
        let time = Local::now().format("%H:%M").to_string();
        inner.status = if stopped {
            inner.t("stopped", &[])
        } else {
            inner.t("last_check", &[("time", &time), ("summary", &summary)])
        };
        if !stopped && inner.cfg.auto_repeat {
            inner.next_run = Some(now() + inner.cfg.repeat_minutes.max(5) as f64 * 60.0);
        }
    }

    /// Finds gallery-dl; downloads it the first time and looks for a new version once a day.
    fn prepare_tool(&self) -> Option<PathBuf> {
        let missing = net::find_tool().is_none();
        if missing || net::tool_check_due() {
            if missing {
                let mut inner = self.lock();
                inner.status = inner.t("tool_installing", &[]);
                let text = inner.status.clone();
                inner.add_log("info", text);
            }
            match net::update_tool(&|| self.stopped()) {
                Ok(Some(version)) => self.log("info", "tool_ready", &[("v", &version)]),
                Ok(None) => {}
                Err(e) if missing => self.log("err", "tool_failed", &[("e", &e)]),
                Err(e) => self.log("log", "tool_update_failed", &[("e", &e)]),
            }
        }
        net::find_tool()
    }

    fn rescan_later(self: &Arc<Self>, last: &mut Instant) {
        if last.elapsed() > Duration::from_secs(4) {
            *last = Instant::now();
            let engine = self.clone();
            thread::spawn(move || engine.rescan());
        }
    }

    /// Downloads the Instagram videos again that version 3.0.0 left in two pieces. The archive
    /// lists them as downloaded, so the normal check would skip them for ever.
    fn repair_split_videos(self: &Arc<Self>, tool: &Path, cfg: &Config) -> usize {
        if !cfg.videos || self.split_videos_checked.load(Ordering::SeqCst) {
            return 0;
        }
        let links = posts::split_videos(Path::new(&cfg.output_dir));
        if !links.is_empty() {
            self.log("info", "ig_split_videos", &[("n", &links.len().to_string())]);
        }
        let mut files = 0;
        for links in links.chunks(100) {
            if self.stopped() {
                break;
            }
            files += self.run_gallery_dl(tool, split_video_args(cfg, net::find_ffmpeg().is_some(), links)).files;
        }
        // once per start: a deleted post would fail again on every check
        self.split_videos_checked.store(!self.stopped(), Ordering::SeqCst);
        files
    }

    fn run_gallery_dl(self: &Arc<Self>, tool: &Path, args: Vec<String>) -> RunResult {
        let mut result = RunResult::default();
        let child = Command::new(tool)
            .args(args)
            .current_dir(app_dir())
            .env("PATH", net::tool_search_path())
            .env("PYTHONUTF8", "1")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .creation_flags(CREATE_NO_WINDOW)
            .spawn();
        let mut child = match child {
            Ok(child) => child,
            Err(e) => {
                self.log("err", "run_failed", &[("e", &e.to_string())]);
                return RunResult { had_error: true, extract_failed: true, ..result };
            }
        };
        let job = Job::with(&child).map(Arc::new);
        *lock(&self.job) = job.clone();
        if self.stopped() {
            // Stop was pressed just before the start
            match job {
                Some(job) => job.kill(),
                None => drop(child.kill()),
            }
        }

        let (send, lines) = mpsc::channel();
        read_lines(child.stdout.take(), send.clone());
        read_lines(child.stderr.take(), send);
        let mut last_scan = Instant::now();
        for line in lines {
            let skipped = line.starts_with("# "); // already downloaded
            result.listed |= skipped;
            if line.is_empty() || skipped {
                continue;
            }
            let low = line.to_lowercase();
            let path = line.trim_start_matches(['✔', ' ']).trim();
            if low.contains("[error]") {
                result.had_error = true;
                result.extract_failed |= !low.contains("[download][error]");
                self.lock().add_log("err", line);
            } else if low.contains("[warning]") {
                self.lock().add_log("warn", line);
            } else if Path::new(path).is_file() {
                result.files += 1;
                result.listed = true;
                self.lock().add_log("ok", path.to_string());
                self.rescan_later(&mut last_scan);
            } else {
                self.lock().add_log("log", line);
            }
        }
        let _ = child.wait();
        *lock(&self.job) = None;
        result
    }

    fn run_instagram_api(self: &Arc<Self>, acc: &Account, cfg: &Config) -> RunResult {
        let mut result = RunResult { listed: true, ..Default::default() };
        if cfg.ig_token.is_empty() || cfg.ig_user_id.is_empty() {
            self.log("err", "ig_not_configured", &[]);
            return RunResult { had_error: true, extract_failed: true, ..result };
        }
        if cfg.instagram_stories {
            self.log("log", "ig_no_stories", &[]);
        }
        let max_posts = if cfg.max_posts > 0 { cfg.max_posts } else { i64::MAX };
        let (mut seen, mut nothing_new) = (0, 0);
        let mut after: Option<String> = None;
        let mut last_scan = Instant::now();
        while !self.stopped() {
            let page = match net::ig_media(cfg, &acc.username, after.as_deref(), 25) {
                Ok(page) => page,
                Err(e) => {
                    let e = self.graph_message(e);
                    self.log("err", "ig_api_error", &[("e", &e)]);
                    return RunResult { had_error: true, extract_failed: true, ..result };
                }
            };
            let dir = Path::new(&cfg.output_dir).join("instagram").join(&page.username);
            let _ = std::fs::create_dir_all(dir.join(".meta"));
            for item in &page.items {
                if self.stopped() || seen >= max_posts {
                    return result;
                }
                seen += 1;
                if !cfg.instagram_reels && item["media_product_type"] == "REELS" {
                    continue;
                }
                let new = self.save_instagram_post(cfg, &page.username, &dir, item);
                if new > 0 {
                    result.files += new;
                    self.rescan_later(&mut last_scan);
                }
                nothing_new = if new > 0 { 0 } else { nothing_new + 1 };
                if cfg.only_new && nothing_new >= 20 {
                    return result;
                }
            }
            after = page.next;
            if after.is_none() {
                break;
            }
            thread::sleep(Duration::from_secs_f64(cfg.sleep.clamp(0.0, 60.0)));
        }
        result
    }

    /// Downloads the new files of one post and returns how many there were.
    fn save_instagram_post(&self, cfg: &Config, user: &str, dir: &Path, item: &Value) -> usize {
        let alone = vec![item.clone()];
        let children = item["children"]["data"].as_array().filter(|c| !c.is_empty()).unwrap_or(&alone);
        let link = item["permalink"].as_str().unwrap_or_default();
        let mut new = 0;
        for (i, child) in children.iter().enumerate() {
            let video = child["media_type"] == "VIDEO";
            if !(if video { cfg.videos } else { cfg.photos }) {
                continue;
            }
            let id = item["id"].as_str().unwrap_or_default();
            let name = format!("{id}_{}.{}", i + 1, if video { "mp4" } else { "jpg" });
            let dest = dir.join(&name);
            if dest.exists() {
                continue;
            }
            let Some(url) = child["media_url"].as_str() else {
                self.log("warn", "ig_no_media_url", &[("url", link)]);
                continue;
            };
            if let Err(e) = net::download_file(url, &dest, &|| self.stopped()) {
                self.log("warn", "download_failed", &[("url", link), ("e", &e)]);
                continue;
            }
            save_json(
                &dir.join(".meta").join(format!("{name}.json")),
                &json!({
                    "category": "instagram", "subcategory": "api", "username": user, "post_id": id,
                    "post_url": item["permalink"], "date": net::ig_timestamp(&item["timestamp"]),
                    "description": item["caption"].as_str().unwrap_or_default(), "num": i + 1,
                    "media_type": child["media_type"],
                }),
            );
            new += 1;
            self.lock().add_log("ok", dest.display().to_string());
        }
        new
    }

    pub fn graph_message(&self, error: GraphError) -> String {
        let inner = self.lock();
        match error {
            GraphError::Token(m) => inner.t("token_invalid", &[("msg", &m)]),
            GraphError::Connection(m) => inner.t("connection_error", &[("e", &m)]),
            GraphError::Other(m) => m,
        }
    }
}

/// Reads one output of a process on its own thread, also when it is not valid UTF-8.
fn read_lines(source: Option<impl Read + Send + 'static>, send: mpsc::Sender<String>) {
    let Some(source) = source else { return };
    thread::spawn(move || {
        let mut reader = BufReader::new(source);
        let mut line = vec![];
        while matches!(reader.read_until(b'\n', &mut line), Ok(n) if n > 0) {
            if send.send(String::from_utf8_lossy(&line).trim_end().to_string()).is_err() {
                break;
            }
            line.clear();
        }
    });
}

/// The options that every gallery-dl run needs.
fn common_args(cfg: &Config, platform: &str, ffmpeg: bool) -> Vec<String> {
    let mut args: Vec<String> = vec![];
    let mut add = |items: &[&str]| args.extend(items.iter().map(|s| s.to_string()));
    add(&["-d", &cfg.output_dir, "--sleep-request", &cfg.sleep.to_string()]);
    // write the details of every file (date, post link...) into the .meta folder
    add(&["-P", "metadata", "-O", "directory=.meta"]);
    // without this, file names with Korean letters arrive as "???"
    add(&["-o", "output.stdout=utf-8", "-o", "output.stderr=utf-8"]);
    if platform == "instagram" && !ffmpeg {
        // Instagram's best quality comes as separate picture and sound, which only ffmpeg can join;
        // without it, take the ready-made video
        add(&["-o", "videos=merged"]);
    }
    let cookie = cfg.cookies.get(platform);
    if cookie.mode == COOKIE_FILE {
        if !cookie.file.is_empty() {
            add(&["--cookies", &cookie.file]);
        }
    } else if cookie.mode != COOKIE_NONE {
        add(&["--cookies-from-browser", &cookie.mode]);
    }
    args
}

fn extension_filter(extensions: &[&str]) -> String {
    let list: Vec<String> = extensions.iter().map(|e| format!("'{e}'")).collect();
    format!("extension.lower() in ({})", list.join(", "))
}

/// Only the videos of the given Instagram posts, also when the archive lists them.
fn split_video_args(cfg: &Config, ffmpeg: bool, links: &[String]) -> Vec<String> {
    let mut args = common_args(cfg, "instagram", ffmpeg);
    args.extend(["--filter".to_string(), extension_filter(&VIDEO_EXTS)]);
    args.extend_from_slice(links);
    args
}

fn gallery_dl_args(cfg: &Config, platform: &str, username: &str, ffmpeg: bool) -> Vec<String> {
    let mut args = common_args(cfg, platform, ffmpeg);
    let mut add = |items: &[&str]| args.extend(items.iter().map(|s| s.to_string()));
    if cfg.only_new {
        // stop after 20 files in a row that were already downloaded
        add(&["--download-archive", &archive_file().to_string_lossy(), "-A", "20"]);
    }
    let range = format!("1-{}", cfg.max_posts);
    if cfg.max_posts > 0 {
        add(&["--post-range", &range]);
    }
    if cfg.photos != cfg.videos {
        let wanted: &[&str] = if cfg.photos { &IMAGE_EXTS } else { &VIDEO_EXTS };
        add(&["--filter", &extension_filter(wanted)]);
    }
    match platform {
        "twitter" => {
            add(&["-o", &format!("retweets={}", cfg.twitter_retweets)]);
            add(&[&format!("https://x.com/{username}/media")]);
        }
        "instagram" => {
            let mut include = String::from("include=posts");
            if cfg.instagram_reels {
                include += ",reels";
            }
            if cfg.instagram_stories {
                include += ",stories";
            }
            add(&["-o", &include, &format!("https://www.instagram.com/{username}/")]);
        }
        _ => {
            add(&["-o", "include=posts"]);
            if cfg.max_posts > 0 {
                // without this the whole account is listed on every check, which takes minutes
                add(&["-o", &format!("tiktok-range={range}")]);
            }
            add(&[&format!("https://www.tiktok.com/@{username}")]);
        }
    }
    args
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gallery_dl_options() {
        let mut cfg = Config { photos: false, max_posts: 5, ..Default::default() };
        cfg.cookies.instagram = Cookie { mode: "firefox".into(), file: String::new() };
        let args = gallery_dl_args(&cfg, "tiktok", "a.b", false).join(" ");
        assert!(args.contains("--post-range 1-5") && args.contains("tiktok-range=1-5"));
        assert!(args.contains("extension.lower() in ('mp4', 'mov', 'webm', 'm4v', 'mkv')"));
        assert!(args.ends_with("https://www.tiktok.com/@a.b") && !args.contains("cookies"));
        assert!(!args.contains("videos=merged"));
        let args = gallery_dl_args(&cfg, "instagram", "a", false).join(" ");
        assert!(args.contains("--cookies-from-browser firefox") && args.contains("include=posts,reels https"));
        assert!(args.contains("videos=merged") && args.contains("--download-archive"));
        assert!(!gallery_dl_args(&cfg, "instagram", "a", true).join(" ").contains("videos=merged"));
        let args = split_video_args(&cfg, false, &["https://www.instagram.com/p/X/".into()]).join(" ");
        assert!(args.contains("videos=merged") && args.contains("--cookies-from-browser firefox"));
        assert!(!args.contains("archive") && args.ends_with("'mkv') https://www.instagram.com/p/X/"));
    }

    #[test]
    fn stale_needs_a_successful_check() {
        let old = now() - 20.0 * 86400.0;
        let mut info = Info { last_post: Some(old), check_ok: false, ..Default::default() };
        Inner::update_stale(&mut info);
        assert!(!info.stale);
        info.check_ok = true;
        info.checked_at = Some(now());
        Inner::update_stale(&mut info);
        assert!(info.stale);
        info.last_post = Some(now());
        Inner::update_stale(&mut info);
        assert!(!info.stale);
    }
}
