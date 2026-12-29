//! Text rules for FanSite posts. Pure functions: no files, no network.
//!
//! - which tab (member) a caption belongs to
//! - the event date written in the caption ({date1})
//! - the "bubble" triggers
//! - Event Name suggestions
//! - the FanSite / bubble copy formats

use chrono::{Datelike, Duration, NaiveDate};
use fancy_regex::{Captures, Regex};
use std::collections::HashMap;
use std::sync::LazyLock;
use unicode_normalization::UnicodeNormalization;

/// Tab order used everywhere. "group" is the "Not defined/Group" tab.
pub const GROUPS: [(&str, &str); 6] = [
    ("sui", "Sui"),
    ("haum", "Haum"),
    ("jiyu", "Jiyu"),
    ("leesol", "Leesol"),
    ("kya", "Kya"),
    ("group", "Not defined/Group"),
];

pub fn group_label(group: &str) -> &'static str {
    GROUPS.iter().find(|(k, _)| *k == group).map_or("Not defined/Group", |(_, v)| v)
}

fn re(pattern: &str) -> Regex {
    Regex::new(pattern).unwrap_or_else(|e| panic!("{pattern}: {e}"))
}

fn hit(regex: &Regex, text: &str) -> bool {
    regex.is_match(text).unwrap_or(false)
}

fn sub(regex: &Regex, text: &str, with: &str) -> String {
    regex.try_replacen(text, 0, with).map_or_else(|_| text.to_string(), |t| t.into_owned())
}

// code names: (tab, short Korean name, full Korean name, latin patterns, longest first)
const MEMBERS: [(&str, &str, &str, &str); 5] = [
    ("sui", "수이", "이수빈", r"lee[\s_\-]*subin|sui"),
    ("haum", "하음", "곽하음", r"kwak[\s_\-]*haum|haum"),
    ("jiyu", "지유", "서지유", r"seo[\s_\-]*jiyu|jiyu"),
    ("leesol", "이솔", "이수민", r"lee[\s_\-]*sumin|leesol"),
    ("kya", "키야", "박지우", r"park[\s_\-]*jiwoo|kya"),
];

// A short Korean name only counts when it does not continue another Korean word
// (e.g. "가수이다" must not match 수이, "키키야" must not match 키야).
// These prefixes are the exception: fans glue them to the name.
const PREFIX: &str = "(?:(?<![가-힣])|(?<=키키)|(?<=우리)|(?<=막내)|(?<=애기)|(?<=아기))";
// Latin names need non-letters around them, or the group name glued in front.
const LATIN_START: &str = "(?:(?<![A-Za-z])|(?<=kiiikiii))";

static MEMBER_PATTERNS: LazyLock<Vec<(&str, Regex)>> = LazyLock::new(|| {
    MEMBERS
        .iter()
        .map(|(key, short, full, latin)| {
            (*key, re(&format!("(?i){full}|{PREFIX}{short}|{LATIN_START}(?:{latin})(?![A-Za-z])")))
        })
        .collect()
});

static URL: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)https?://\S+|www\.\S+"));
static MENTION: LazyLock<Regex> = LazyLock::new(|| re(r"(?<![\w.])@[A-Za-z0-9_.]+"));
static HASHTAG: LazyLock<Regex> = LazyLock::new(|| re(r"[#＃][^\s#＃]+"));
static BUBBLE: LazyLock<Regex> = LazyLock::new(|| re("(?i)bubble|🫧|버블"));

/// Normalised caption without links and @mentions.
fn clean(caption: &str) -> String {
    let text: String = caption.nfkc().collect();
    sub(&MENTION, &sub(&URL, &text, " "), " ")
}

// --------------------------------------------------------------------------- members / bubble

/// Exactly one member named -> that member; none or several -> "group".
pub fn detect_member(caption: &str) -> &'static str {
    let text = clean(caption);
    let mut found = MEMBER_PATTERNS.iter().filter(|(_, p)| hit(p, &text)).map(|(k, _)| *k);
    match (found.next(), found.next()) {
        (Some(one), None) => one,
        _ => "group",
    }
}

pub fn has_bubble(caption: &str) -> bool {
    hit(&BUBBLE, &clean(caption))
}

// --------------------------------------------------------------------------- dates

const MONTHS: [&str; 12] = ["jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"];
const MONTH: &str = "(jan(?:uary)?|feb(?:ruary)?|mar(?:ch)?|apr(?:il)?|may|june?|july?|aug(?:ust)?|\
                     sep(?:t(?:ember)?)?|oct(?:ober)?|nov(?:ember)?|dec(?:ember)?)";

/// Which groups of a match hold the (year, month, day); 0 = the pattern has no year.
type Parts = (usize, usize, usize);

static EXPLICIT: LazyLock<Vec<(Regex, Parts)>> = LazyLock::new(|| {
    vec![
        // 2026.12.25 / 26-12-25 / 26. 12. 25
        (re(r"(?<!\d)(20\d\d|\d\d)[ ]?([./\-])[ ]?(\d{1,2})[ ]?\2[ ]?(\d{1,2})(?!\d)"), (1, 3, 4)),
        // 20261225
        (re(r"(?<!\d)(20\d\d)(\d\d)(\d\d)(?!\d)"), (1, 2, 3)),
        // 261225
        (re(r"(?<!\d)(\d\d)(\d\d)(\d\d)(?!\d)"), (1, 2, 3)),
        // (2026년) 12월 25일
        (re(r"(?:(?<!\d)(20\d\d|\d\d)\s*년\s*)?(?<!\d)(\d{1,2})\s*월\s*(\d{1,2})\s*일"), (1, 2, 3)),
        // Dec 25 / DEC.25, 2026
        (
            re(&format!(
                r"(?i)(?<![A-Za-z]){MONTH}(?![A-Za-z])\.?\s*(\d{{1,2}})(?:st|nd|rd|th)?(?!\d)(?:,?\s*(20\d\d))?"
            )),
            (3, 1, 2),
        ),
        // 25 Dec / 25th December 2026
        (
            re(&format!(r"(?i)(?<![\d./])(\d{{1,2}})(?:st|nd|rd|th)?\s*{MONTH}(?![A-Za-z])(?:\.?,?\s*(20\d\d))?")),
            (3, 2, 1),
        ),
        // 12/25 and 12.25 (two-digit day, so counters such as "1/2" are not dates)
        (re(r"(?<![\d./])(\d{1,2})[/.](\d\d)(?![\d/]|\.\d)"), (0, 1, 2)),
    ]
});
// 1225 standing on its own
static BARE: LazyLock<Vec<(Regex, Parts)>> =
    LazyLock::new(|| vec![(re(r"(?<![A-Za-z0-9:/_])(?<!\d[.,])(\d\d)(\d\d)(?![A-Za-z0-9:/%_]|[.,]\d)"), (0, 1, 2))]);

/// Turns the pieces into a real date, not later than the post (1 day of slack).
fn resolve(m: &Captures<str>, (year, month, day): Parts, posted: NaiveDate) -> Option<NaiveDate> {
    let number = |s: &str| s.parse::<u32>().ok();
    let month = m.get(month)?.as_str();
    let month = number(month).or_else(|| {
        let short = month.get(..3)?.to_lowercase();
        MONTHS.iter().position(|x| *x == short).map(|i| i as u32 + 1)
    })?;
    let day = number(m.get(day)?.as_str())?;
    let years = match (year > 0).then(|| m.get(year)).flatten() {
        Some(y) => {
            let y = number(y.as_str())? as i32;
            vec![if y < 100 { y + 2000 } else { y }]
        }
        None => vec![posted.year() + 1, posted.year(), posted.year() - 1],
    };
    years
        .into_iter()
        .filter_map(|y| NaiveDate::from_ymd_opt(y, month, day))
        .find(|d| *d <= posted + Duration::days(1) && (posted - *d).num_days() <= 6 * 366)
}

fn first_date(text: &str, patterns: &[(Regex, Parts)], posted: NaiveDate) -> Option<NaiveDate> {
    let mut best: Option<(usize, NaiveDate)> = None;
    for (regex, parts) in patterns {
        for m in regex.captures_iter(text).flatten() {
            let start = m.get(0).map_or(0, |g| g.start());
            if best.is_some_and(|(at, _)| start >= at) {
                break;
            }
            if let Some(d) = resolve(&m, *parts, posted) {
                best = Some((start, d));
            }
        }
    }
    best.map(|(_, d)| d)
}

/// The event date written in the caption as "YYMMDD".
/// `posted` is the publication date (used to guess the year).
/// Complete dates win over a bare MMDD, and the normal text wins over hashtags.
pub fn detect_date(caption: &str, posted: NaiveDate) -> Option<String> {
    let text = clean(caption);
    let body = sub(&HASHTAG, &text, " ");
    let tags: Vec<String> = HASHTAG.find_iter(&text).flatten().map(|m| m.as_str().chars().skip(1).collect()).collect();
    for part in [body, tags.join(" ")] {
        for patterns in [&*EXPLICIT, &*BARE] {
            if let Some(d) = first_date(&part, patterns, posted) {
                return Some(d.format("%y%m%d").to_string());
            }
        }
    }
    None
}

/// A date typed by the user. Returns "YYMMDD".
pub fn parse_manual_date(value: &str, posted: NaiveDate) -> Option<String> {
    let value = value.trim();
    if value.len() == 6 && value.bytes().all(|b| b.is_ascii_digit()) {
        let n = |r: std::ops::Range<usize>| value[r].parse::<u32>().unwrap_or(0);
        return NaiveDate::from_ymd_opt(2000 + n(0..2) as i32, n(2..4), n(4..6)).map(|_| value.to_string());
    }
    detect_date(value, posted)
}

// --------------------------------------------------------------------------- Event Name suggestions

static KEYWORDS: LazyLock<Vec<(Regex, &str)>> = LazyLock::new(|| {
    [
        (r"팬\s*싸|팬\s*사인|fan[\s\-]*sign", "Fansign"),
        (r"영통|video[\s\-]*call", "Video Call Event"),
        (r"출국|departure", "Airport Departure"),
        (r"입국|arrival", "Airport Arrival"),
        (r"팝업|pop[\s\-]*up", "Pop-up Event"),
        (r"쇼케이스|showcase", "Showcase"),
        (r"뮤직\s*뱅크|뮤뱅|music\s*bank", "Music Bank"),
        (r"음악\s*중심|음중|music\s*core", "Music Core"),
        (r"인기\s*가요|inkigayo", "Inkigayo"),
        (r"엠\s*카|m\s*countdown", "M Countdown"),
        (r"대학\s*축제|university\s*festival", "University Festival"),
        (r"콘서트|concert", "Concert"),
    ]
    .map(|(p, label)| (re(&format!("(?i){p}")), label))
    .into()
});
static AIRPORT: LazyLock<Regex> = LazyLock::new(|| re("(?i)공항|airport"));
static WEEKDAY: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?i)[(\[]\s*(?:월|화|수|목|금|토|일|mon|tue|wed|thu|fri|sat|sun)(?:요일|day)?\.?\s*[)\]]"));
static NOISE_WORDS: LazyLock<Regex> =
    LazyLock::new(|| re("(?i)(?<![A-Za-z])(?:preview|previews|hq|uhd|4k)(?![A-Za-z])|프리뷰|선공개|고화질"));
static NOISE_LINE: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?i)©|ⓒ|(?<![A-Za-z])(?:cr|credit|copyright)(?![A-Za-z])|do\s*not|don'?t\s+(?:edit|crop|repost)|금지|all rights reserved",
    )
});
static NOISE_SEGMENT: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?i)^(?:photos?|pics?|pictures?|update|fancam|fan\s*site|official|data|kiiikiii|키키|more|full|the|and|by|for|with)$",
    )
});
static SPLIT: LazyLock<Regex> =
    LazyLock::new(|| re(r"[|/\\·•ㆍ~～\[\]()【】「」『』《》<>{},_:;=+*\^]+|\s[\-–—]+\s|[.!?]+(?:\s|$)"));

/// Possible Event Names found in one caption.
pub fn name_candidates(caption: &str) -> Vec<String> {
    let text = sub(&HASHTAG, &clean(caption), " ");
    let mut found: Vec<String> =
        KEYWORDS.iter().filter(|(p, _)| hit(p, &text)).map(|(_, label)| label.to_string()).collect();
    if !found.iter().any(|n| n.starts_with("Airport")) && hit(&AIRPORT, &text) {
        found.push("Airport".into());
    }

    let line_break = |c: char| {
        matches!(c, '\n' | '\r' | '\u{b}' | '\u{c}' | '\u{1c}'..='\u{1e}' | '\u{85}' | '\u{2028}' | '\u{2029}')
    };
    for line in sub(&WEEKDAY, &text, " ").split(line_break) {
        if hit(&NOISE_LINE, line) {
            continue;
        }
        let mut line = line.to_string();
        for (regex, _) in EXPLICIT.iter().chain(BARE.iter()) {
            line = sub(regex, &line, " | ");
        }
        line = sub(&BUBBLE, &sub(&NOISE_WORDS, &line, " "), " ");
        for (_, pattern) in MEMBER_PATTERNS.iter() {
            line = sub(pattern, &line, " ");
        }
        for segment in SPLIT.split(&line).flatten() {
            // drop emojis and decoration, keep letters, digits and basic punctuation
            let kept: String =
                segment.chars().map(|c| if c.is_alphanumeric() || " '&!-.".contains(c) { c } else { ' ' }).collect();
            let joined = kept.split_whitespace().collect::<Vec<_>>().join(" ");
            let name = joined.trim_matches(|c| " '&!-.".contains(c));
            if (2..=50).contains(&name.chars().count())
                && name.chars().any(char::is_alphabetic)
                && !hit(&NOISE_SEGMENT, name)
            {
                found.push(name.to_string());
            }
        }
    }
    found
}

/// Suggestions for one date, from the candidates of all the captions of that date.
pub fn suggest_names<'a>(captions: impl Iterator<Item = &'a Vec<String>>) -> Vec<String> {
    let mut count: HashMap<String, usize> = HashMap::new();
    let mut first: Vec<(String, &String)> = vec![];
    for candidates in captions {
        for (i, name) in candidates.iter().enumerate() {
            if candidates[..i].contains(name) {
                continue;
            }
            let low = name.to_lowercase();
            let n = count.entry(low.clone()).or_default();
            *n += 1;
            if *n == 1 {
                first.push((low, name));
            }
        }
    }
    let known = |n: &str| n == "Airport" || KEYWORDS.iter().any(|(_, label)| *label == n);
    first.sort_by_key(|(low, name)| (!known(name), std::cmp::Reverse(count[low])));
    first.into_iter().take(8).map(|(_, name)| name.clone()).collect()
}

// --------------------------------------------------------------------------- copy formats

pub fn fansite_text(date1: Option<&str>, event_name: Option<&str>, url: &str) -> String {
    let name = event_name.filter(|n| !n.is_empty()).unwrap_or("Event Name");
    format!("`{}` **{name}**\n<{url}>", date1.unwrap_or("??????"))
}

pub fn bubble_text(date1: Option<&str>) -> String {
    format!("`{}` **bubble**", date1.unwrap_or("??????"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    /// tests/fansite_cases.json holds captions with the answers of the original Python code.
    #[test]
    fn same_answers_as_the_python_version() {
        let cases: Vec<Value> = serde_json::from_str(include_str!("../tests/fansite_cases.json")).unwrap();
        assert!(cases.len() > 1000);
        let mut wrong = vec![];
        for c in &cases {
            let text = c["caption"].as_str().unwrap();
            let posted: NaiveDate = c["posted"].as_str().unwrap().parse().unwrap();
            let got = serde_json::json!({
                "member": detect_member(text), "bubble": has_bubble(text), "date": detect_date(text, posted),
                "manual": parse_manual_date(text, posted), "names": name_candidates(text),
            });
            if got != c["answer"] {
                wrong.push(format!("{text:?} ({posted})\n  python: {}\n  rust:   {got}", c["answer"]));
            }
        }
        assert!(
            wrong.is_empty(),
            "{} of {} differ:\n{}",
            wrong.len(),
            cases.len(),
            wrong[..wrong.len().min(8)].join("\n")
        );
    }

    #[test]
    fn same_suggestions_as_the_python_version() {
        let cases: Vec<Value> = serde_json::from_str(include_str!("../tests/suggest_cases.json")).unwrap();
        for c in &cases {
            let lists: Vec<Vec<String>> =
                c["captions"].as_array().unwrap().iter().map(|x| name_candidates(x.as_str().unwrap())).collect();
            assert_eq!(serde_json::json!(suggest_names(lists.iter())), c["answer"], "{}", c["captions"]);
        }
    }
}
