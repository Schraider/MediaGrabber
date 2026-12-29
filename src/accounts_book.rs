//! accounts.xlsx: the list of followed accounts.
//!
//! The workbook is the source of truth. Changes made in the app are queued as
//! operations and written into it; while Excel has the file open they stay queued
//! and are applied on top of whatever the file contains.
//!
//! Layout (links start on row 7; the narrow column to the left of each link column
//! holds the marks "b" and pale red, both managed by the app):
//!
//!     C Sui | E Haum | G Jiyu | I Leesol | K Kya | M Group official | O Group FanSites

use crate::config::{Account, PendingOp, account_id};
use fancy_regex::Regex;
use std::collections::{HashMap, HashSet};
use std::io::Cursor;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::sync::LazyLock;
use std::time::SystemTime;
use umya_spreadsheet::{HorizontalAlignmentValues, PatternValues, Spreadsheet, Worksheet};

const SHEET: &str = "Accounts";
const FIRST_ROW: u32 = 7;
/// (group, type, link column number). The mark column is always one to the left.
const COLUMNS: [(&str, &str, u32); 7] = [
    ("sui", "fansite", 3),
    ("haum", "fansite", 5),
    ("jiyu", "fansite", 7),
    ("leesol", "fansite", 9),
    ("kya", "fansite", 11),
    ("group", "official", 13),
    ("group", "fansite", 15),
];
/// (cell, title, word the header must still contain for the layout to be recognised)
const HEADERS: [(&str, &str, Option<&str>); 8] = [
    ("B5", "Sui", Some("sui")),
    ("D5", "Haum", Some("haum")),
    ("F5", "Jiyu", Some("jiyu")),
    ("H5", "Leesol", Some("leesol")),
    ("J5", "Kya", Some("kya")),
    ("L5", "Not defined/Group", Some("group")),
    ("M6", "Official Accounts", None),
    ("O6", "FanSites", None),
];
const WIDE: f64 = 27.43; // three times Excel's standard column width
const RED: &str = "FFA8A8";

static LINKS: LazyLock<[(&str, Regex); 3]> = LazyLock::new(|| {
    [
        ("twitter", r"(?i)^(?:https?://)?(?:www\.|mobile\.)?(?:twitter|x)\.com/@?([\w.\-]+)"),
        ("instagram", r"(?i)^(?:https?://)?(?:www\.)?instagram\.com/@?([\w.\-]+)"),
        ("tiktok", r"(?i)^(?:https?://)?(?:www\.|m\.)?tiktok\.com/@([\w.\-]+)"),
    ]
    .map(|(p, r)| (p, Regex::new(r).expect("link pattern")))
});
/// First path part of links that are not profiles (posts, search pages...).
const RESERVED: [&str; 13] =
    ["p", "reel", "reels", "stories", "tv", "explore", "i", "home", "intent", "search", "share", "hashtag", ""];

pub fn is_reserved(name: &str) -> bool {
    RESERVED.contains(&name.to_lowercase().as_str())
}

/// Profile link -> (platform, username).
pub fn parse_link(text: &str) -> Option<(String, String)> {
    let text = text.trim();
    LINKS.iter().find_map(|(platform, regex)| {
        let user = regex.captures(text).ok()??.get(1)?.as_str();
        (!is_reserved(user)).then(|| (platform.to_string(), user.to_string()))
    })
}

pub fn profile_link(platform: &str, username: &str) -> String {
    match platform {
        "twitter" => format!("https://x.com/{username}"),
        "instagram" => format!("https://www.instagram.com/{username}/"),
        _ => format!("https://www.tiktok.com/@{username}"),
    }
}

/// One account line of the workbook.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub platform: String,
    pub username: String,
    pub group: String,
    pub kind: String,
    pub excel_b: bool,
}

impl Entry {
    pub fn id(&self) -> String {
        account_id(&self.platform, &self.username)
    }
}

/// Applies queued operations to the account list (used when the file can't be read).
pub fn apply_ops(accounts: &[Account], ops: &[PendingOp]) -> Vec<Entry> {
    let mut result: Vec<Entry> = accounts
        .iter()
        .map(|a| Entry {
            platform: a.platform.clone(),
            username: a.username.clone(),
            group: a.group.clone(),
            kind: a.kind.clone(),
            excel_b: false,
        })
        .collect();
    for op in ops {
        let key = account_id(&op.platform, &op.username);
        if op.op == "delete" {
            result.retain(|e| e.id() != key);
        } else if !result.iter().any(|e| e.id() == key) {
            result.push(Entry {
                platform: op.platform.clone(),
                username: op.username.clone(),
                group: op.group.clone(),
                kind: op.kind.clone(),
                excel_b: false,
            });
        }
    }
    result
}

// --------------------------------------------------------------------------- cells

fn value(ws: &Worksheet, col: u32, row: u32) -> String {
    ws.get_cell((col, row)).map(|c| c.get_value().into_owned()).unwrap_or_default()
}

/// The account in a cell: its text, or else its hyperlink.
fn link_of(ws: &Worksheet, col: u32, row: u32) -> Option<(String, String)> {
    let text = value(ws, col, row);
    if text.is_empty() {
        return None;
    }
    parse_link(&text).or_else(|| parse_link(ws.get_cell((col, row))?.get_hyperlink()?.get_url()))
}

fn is_red(ws: &Worksheet, col: u32, row: u32) -> bool {
    ws.get_cell((col, row))
        .and_then(|c| c.get_style().get_fill()?.get_pattern_fill())
        .filter(|p| *p.get_pattern_type() == PatternValues::Solid)
        .and_then(|p| p.get_foreground_color())
        .is_some_and(|c| c.get_argb().to_uppercase().ends_with(RED))
}

fn last_row(ws: &Worksheet, col: u32) -> u32 {
    (FIRST_ROW..=ws.get_highest_row().max(FIRST_ROW - 1))
        .rev()
        .find(|row| !value(ws, col, *row).is_empty())
        .unwrap_or(FIRST_ROW - 1)
}

fn cell_name(col: u32, row: u32) -> String {
    format!("{}{row}", (b'A' + col as u8 - 1) as char)
}

/// Deletes one entry and shifts the ones below (link and mark columns only).
fn remove_row(ws: &mut Worksheet, col: u32, row: u32) {
    let last = last_row(ws, col);
    for c in [col - 1, col] {
        for r in row..last {
            match ws.get_cell((c, r + 1)).cloned() {
                Some(mut moved) => {
                    let target = ws.get_cell_mut((c, r));
                    *moved.get_coordinate_mut() = target.get_coordinate().clone();
                    *target = moved;
                }
                // removed completely: an emptied cell would keep its hyperlink
                None => {
                    ws.remove_cell((c, r));
                }
            }
        }
        ws.remove_cell((c, last));
    }
}

struct Found {
    entries: Vec<Entry>,
    invalid: Vec<String>,
    duplicates: Vec<String>,
}

fn entries(ws: &Worksheet) -> Found {
    let mut found = Found { entries: vec![], invalid: vec![], duplicates: vec![] };
    let mut seen = HashSet::new();
    for (group, kind, col) in COLUMNS {
        for row in FIRST_ROW..=last_row(ws, col) {
            let text = value(ws, col, row);
            if text.is_empty() {
                continue;
            }
            let Some((platform, username)) = link_of(ws, col, row) else {
                found.invalid.push(format!("{}: {text}", cell_name(col, row)));
                continue;
            };
            if !seen.insert(account_id(&platform, &username)) {
                found.duplicates.push(format!("{}: {text}", cell_name(col, row)));
                continue;
            }
            let excel_b = value(ws, col - 1, row).trim().eq_ignore_ascii_case("b");
            found.entries.push(Entry { platform, username, group: group.into(), kind: kind.into(), excel_b });
        }
    }
    found
}

fn add(ws: &mut Worksheet, platform: &str, username: &str, group: &str, kind: &str) -> bool {
    let key = account_id(platform, username);
    if entries(ws).entries.iter().any(|e| e.id() == key) {
        return false;
    }
    let col = COLUMNS.iter().find(|(g, t, _)| *g == group && (*t == kind || *g != "group")).map_or(13, |c| c.2);
    let row = last_row(ws, col) + 1;
    ws.get_cell_mut((col, row)).set_value_string(profile_link(platform, username));
    true
}

fn delete(ws: &mut Worksheet, platform: &str, username: &str) -> bool {
    let key = account_id(platform, username);
    let mut changed = false;
    for (_, _, col) in COLUMNS {
        for row in (FIRST_ROW..=last_row(ws, col)).rev() {
            if link_of(ws, col, row).is_some_and(|(p, u)| account_id(&p, &u) == key) {
                remove_row(ws, col, row);
                changed = true;
            }
        }
    }
    changed
}

/// account id -> (has the "b" mark, is pale red)
pub type Marks = HashMap<String, (bool, bool)>;

fn apply_marks(ws: &mut Worksheet, marks: &Marks) -> bool {
    let mut changed = false;
    for (_, _, col) in COLUMNS {
        for row in FIRST_ROW..=ws.get_highest_row() {
            let (has_b, red) = link_of(ws, col, row)
                .and_then(|(p, u)| marks.get(&account_id(&p, &u)).copied())
                .unwrap_or((false, false));
            let mark = value(ws, col - 1, row).trim().to_lowercase();
            if has_b && mark.is_empty() {
                let cell = ws.get_cell_mut((col - 1, row));
                cell.set_value_string("b");
                cell.get_style_mut().get_alignment_mut().set_horizontal(HorizontalAlignmentValues::Center);
                changed = true;
            } else if !has_b && mark == "b" {
                ws.get_cell_mut((col - 1, row)).set_blank();
                changed = true;
            }
            let was_red = is_red(ws, col - 1, row);
            if red && !was_red {
                ws.get_cell_mut((col - 1, row)).get_style_mut().set_background_color_solid(format!("FF{RED}"));
                changed = true;
            } else if !red && was_red {
                ws.get_cell_mut((col - 1, row)).get_style_mut().remove_fill();
                changed = true;
            }
        }
    }
    changed
}

/// Writes missing headers. Returns (changed, the sheet was empty).
fn ensure_layout(ws: &mut Worksheet) -> Result<(bool, bool), String> {
    let has_content = ws.get_cell_collection().iter().any(|c| !c.get_value().is_empty());
    let text = |ws: &Worksheet, name: &str| ws.get_cell(name).map(|c| c.get_value().into_owned()).unwrap_or_default();
    let recognised =
        HEADERS.iter().any(|(name, _, key)| key.is_some_and(|k| text(ws, name).to_lowercase().contains(k)));
    if has_content && !recognised {
        return Err("the header row was not found where expected (row 5); were rows or columns moved?".into());
    }
    let mut changed = false;
    for (name, title, _) in HEADERS {
        if text(ws, name).is_empty() {
            let cell = ws.get_cell_mut(name);
            cell.set_value_string(title);
            cell.get_style_mut().get_font_mut().set_name("Calibri").set_size(11.0).set_bold(true);
            changed = true;
        }
    }
    if !has_content {
        for (_, _, col) in COLUMNS {
            ws.get_column_dimension_by_number_mut(&col).set_width(WIDE);
        }
    }
    Ok((changed, !has_content))
}

// --------------------------------------------------------------------------- file

pub struct SyncResult {
    pub entries: Vec<Entry>,
    pub invalid: Vec<String>,
    pub duplicates: Vec<String>,
    /// Nothing was written and the operations must stay queued.
    pub locked: bool,
}

pub type Signature = Option<(SystemTime, u64)>;

pub struct AccountBook {
    path: PathBuf,
}

impl AccountBook {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn signature(&self) -> Signature {
        let meta = std::fs::metadata(&self.path).ok()?;
        Some((meta.modified().ok()?, meta.len()))
    }

    /// Reads the workbook, applies the queued operations and the marks, and saves
    /// only if something changed. `seed` fills a new workbook.
    pub fn sync(
        &self,
        seed: &[Account],
        pending: &[PendingOp],
        marks_for: &mut dyn FnMut(&[Entry]) -> Marks,
    ) -> Result<SyncResult, String> {
        // the xlsx reader can panic on damaged files; that must not stop the app
        catch_unwind(AssertUnwindSafe(|| self.sync_inner(seed, pending, marks_for)))
            .unwrap_or_else(|_| Err("the file is damaged or not a normal xlsx file".into()))
    }

    fn sync_inner(
        &self,
        seed: &[Account],
        pending: &[PendingOp],
        marks_for: &mut dyn FnMut(&[Entry]) -> Marks,
    ) -> Result<SyncResult, String> {
        let mut changed = false;
        let mut book = if self.path.exists() {
            let bytes = std::fs::read(&self.path).map_err(|e| e.to_string())?;
            umya_spreadsheet::reader::xlsx::read_reader(Cursor::new(bytes), true).map_err(|e| format!("{e:?}"))?
        } else {
            changed = true;
            let mut book = umya_spreadsheet::new_file();
            if let Some(ws) = book.get_sheet_mut(&0) {
                ws.set_name(SHEET);
            }
            book
        };
        let index = book.get_sheet_collection().iter().position(|s| s.get_name() == SHEET).unwrap_or(0);
        let ws = book.get_sheet_mut(&index).ok_or("the workbook has no sheets")?;

        let (layout_changed, fresh) = ensure_layout(ws)?;
        changed |= layout_changed;
        if fresh {
            for a in seed {
                changed |= add(ws, &a.platform, &a.username, &a.group, &a.kind);
            }
        }
        for op in pending {
            changed |= if op.op == "add" {
                add(ws, &op.platform, &op.username, &op.group, &op.kind)
            } else {
                delete(ws, &op.platform, &op.username)
            };
        }
        let found = entries(ws);
        changed |= apply_marks(ws, &marks_for(&found.entries));
        let locked = changed && !self.save(&book)?;
        Ok(SyncResult { entries: found.entries, invalid: found.invalid, duplicates: found.duplicates, locked })
    }

    /// False when another program holds the file.
    fn save(&self, book: &Spreadsheet) -> Result<bool, String> {
        let mut buffer = Cursor::new(Vec::new());
        umya_spreadsheet::writer::xlsx::write_writer(book, &mut buffer).map_err(|e| format!("{e:?}"))?;
        if self.path.exists() && std::fs::OpenOptions::new().read(true).write(true).open(&self.path).is_err() {
            return Ok(false);
        }
        let tmp = self.path.with_file_name("accounts.xlsx.tmp");
        let written = std::fs::write(&tmp, buffer.into_inner()).and_then(|_| std::fs::rename(&tmp, &self.path));
        if written.is_err() {
            let _ = std::fs::remove_file(&tmp);
        }
        Ok(written.is_ok())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn op(op: &str, platform: &str, username: &str, group: &str, kind: &str) -> PendingOp {
        PendingOp {
            op: op.into(),
            platform: platform.into(),
            username: username.into(),
            group: group.into(),
            kind: kind.into(),
        }
    }

    #[test]
    fn links() {
        let ok = |t: &str| parse_link(t).map(|(p, u)| format!("{p}/{u}"));
        assert_eq!(ok("https://x.com/@We_KiiiKiii?s=20").as_deref(), Some("twitter/We_KiiiKiii"));
        assert_eq!(ok(" instagram.com/kiiikiii.official/ ").as_deref(), Some("instagram/kiiikiii.official"));
        assert_eq!(ok("https://www.tiktok.com/@a.b").as_deref(), Some("tiktok/a.b"));
        assert_eq!(ok("https://www.instagram.com/p/ABC/"), None);
        assert_eq!(ok("hello"), None);
    }

    #[test]
    fn deleting_above_an_empty_row_leaves_no_hyperlink() {
        let mut book = umya_spreadsheet::new_file();
        let ws = book.get_sheet_mut(&0).unwrap();
        ws.get_cell_mut("C7").set_value_string("Dear Sui").get_hyperlink_mut().set_url("https://x.com/Dear_Sui");
        ws.get_cell_mut("C9").set_value_string("https://x.com/other");
        assert!(delete(ws, "twitter", "dear_sui"));
        assert_eq!(value(ws, 3, 8), "https://x.com/other");
        assert!(ws.get_cell("C7").is_none_or(|c| c.get_hyperlink().is_none() && c.get_value().is_empty()));
    }

    #[test]
    fn add_mark_delete_round_trip() {
        let dir = std::env::temp_dir().join(format!("mg_book_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let book = AccountBook::new(dir.join("accounts.xlsx"));
        let _ = std::fs::remove_file(&book.path);
        let ops = [
            op("add", "twitter", "one", "sui", "fansite"),
            op("add", "twitter", "two", "sui", "fansite"),
            op("add", "twitter", "three", "sui", "fansite"),
            op("add", "tiktok", "off", "group", "official"),
            op("add", "twitter", "ONE", "kya", "fansite"), // already listed
        ];
        let mut marks =
            |e: &[Entry]| e.iter().map(|e| (e.id(), (e.username == "two", e.username == "three"))).collect();
        let r = book.sync(&[], &ops, &mut marks).unwrap();
        assert_eq!(r.entries.len(), 4);

        // nothing to do: the file must stay untouched
        let before = book.signature();
        let r = book.sync(&[], &[], &mut marks).unwrap();
        assert!(!r.locked && book.signature() == before);
        assert!(r.entries.iter().find(|e| e.username == "two").unwrap().excel_b);

        // the marks move up together with their account
        let r = book.sync(&[], &[op("delete", "twitter", "one", "sui", "fansite")], &mut marks).unwrap();
        let names: Vec<_> = r.entries.iter().map(|e| (e.username.as_str(), e.excel_b)).collect();
        assert_eq!(names, [("two", true), ("three", false), ("off", false)]);

        // Excel keeps the file open: nothing is written, the operation stays queued
        use std::os::windows::fs::OpenOptionsExt;
        let held = std::fs::OpenOptions::new().read(true).write(true).share_mode(1).open(&book.path).unwrap();
        let r = book.sync(&[], &[op("add", "twitter", "four", "sui", "fansite")], &mut marks).unwrap();
        assert!(r.locked && r.entries.len() == 4);
        drop(held);
        assert_eq!(book.sync(&[], &[], &mut marks).unwrap().entries.len(), 3);

        std::fs::write(&book.path, b"not an excel file").unwrap();
        assert!(book.sync(&[], &[], &mut marks).is_err());
        assert_eq!(std::fs::read(&book.path).unwrap(), b"not an excel file");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
