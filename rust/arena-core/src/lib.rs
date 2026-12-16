//! Arena Core — Rust → WebAssembly performance engine.
//! Zero dependencies. Powers fuzzy search, trending scores, hashtag
//! analytics and composer text analysis at native speed in the browser.
//! Protocol: fields separated by \u{1f}, records by \u{1e}.
//! Results are returned as a packed u64: (ptr << 32) | len.

use std::collections::HashMap;
use std::mem;

// ---------- FFI memory ----------
#[no_mangle]
pub extern "C" fn alloc(size: usize) -> *mut u8 {
    let mut buf = Vec::with_capacity(size);
    let ptr = buf.as_mut_ptr();
    mem::forget(buf);
    ptr
}

#[no_mangle]
pub extern "C" fn dealloc(ptr: *mut u8, size: usize) {
    unsafe {
        let _ = Vec::from_raw_parts(ptr, 0, size);
    }
}

fn pack(bytes: Vec<u8>) -> u64 {
    let ptr = bytes.as_ptr() as u64;
    let len = bytes.len() as u64;
    mem::forget(bytes);
    (ptr << 32) | len
}

unsafe fn read_str<'a>(ptr: *const u8, len: usize) -> &'a str {
    let slice = std::slice::from_raw_parts(ptr, len);
    std::str::from_utf8_unchecked(slice)
}

// ---------- Fuzzy search ----------
// subsequence + substring + word-prefix scoring
fn fuzzy_score(query: &str, text: &str) -> i64 {
    if query.is_empty() {
        return 1;
    }
    let q = query.to_lowercase();
    let t = text.to_lowercase();
    let mut score: i64 = 0;
    if t.contains(&q) {
        score += 120;
        if t.starts_with(&q) {
            score += 40;
        }
    }
    for word in t.split_whitespace() {
        if word.starts_with(&q) {
            score += 55;
            break;
        }
    }
    // subsequence match
    let (qb, tb) = (q.as_bytes(), t.as_bytes());
    let (mut qi, mut run, mut best) = (0usize, 0i64, 0i64);
    for &c in tb {
        if qi < qb.len() && c == qb[qi] {
            qi += 1;
            run += 1;
            best = best.max(run);
        } else {
            run = 0;
        }
    }
    if qi == qb.len() {
        score += 30 + best * 3;
    }
    score
}

/// input  records: id \x1f title \x1f body   (\x1e separated)
/// output lines:  id=score   (best first, score > 0, max 40)
#[no_mangle]
pub extern "C" fn search(
    q_ptr: *const u8,
    q_len: usize,
    data_ptr: *const u8,
    data_len: usize,
) -> u64 {
    let query = unsafe { read_str(q_ptr, q_len) };
    let data = unsafe { read_str(data_ptr, data_len) };
    let mut scored: Vec<(&str, i64)> = Vec::new();
    for rec in data.split('\u{1e}') {
        let mut f = rec.split('\u{1f}');
        let (Some(id), Some(title), Some(body)) = (f.next(), f.next(), f.next()) else {
            continue;
        };
        let s = fuzzy_score(query, title) * 2 + fuzzy_score(query, body);
        if s > 0 {
            scored.push((id, s));
        }
    }
    scored.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    scored.truncate(40);
    let out = scored
        .iter()
        .map(|(id, s)| format!("{}={}", id, s))
        .collect::<Vec<_>>()
        .join("\n");
    pack(out.into_bytes())
}

// ---------- Trending ----------
// input lines: id \x1f likes \x1f comments \x1f age_hours
// score = (likes*3 + comments*5 + reacts*2 + 1) / (age + 2)^1.25
#[no_mangle]
pub extern "C" fn trending(data_ptr: *const u8, data_len: usize) -> u64 {
    let data = unsafe { read_str(data_ptr, data_len) };
    let mut scored: Vec<(&str, i64)> = Vec::new();
    for rec in data.split('\u{1e}') {
        let mut f = rec.split('\u{1f}');
        let (Some(id), Some(l), Some(c), Some(a)) = (f.next(), f.next(), f.next(), f.next())
        else {
            continue;
        };
        let likes: f64 = l.parse().unwrap_or(0.0);
        let comments: f64 = c.parse().unwrap_or(0.0);
        let age: f64 = a.parse().unwrap_or(0.0);
        let raw = (likes * 3.0 + comments * 5.0 + 1.0) / (age + 2.0).powf(1.25);
        scored.push((id, (raw * 100.0) as i64));
    }
    scored.sort_by(|a, b| b.1.cmp(&a.1));
    let out = scored
        .iter()
        .map(|(id, s)| format!("{}={}", id, s))
        .collect::<Vec<_>>()
        .join("\n");
    pack(out.into_bytes())
}

// ---------- Hashtag analytics ----------
// input: any text blob → output lines: #tag=count (top 24)
#[no_mangle]
pub extern "C" fn tags(data_ptr: *const u8, data_len: usize) -> u64 {
    let data = unsafe { read_str(data_ptr, data_len) };
    let mut counts: HashMap<String, u32> = HashMap::new();
    for part in data.split('#').skip(1) {
        let tag: String = part
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect::<String>()
            .to_lowercase();
        if tag.len() > 1 {
            *counts.entry(tag).or_insert(0) += 1;
        }
    }
    let mut v: Vec<(String, u32)> = counts.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    v.truncate(24);
    let out = v
        .iter()
        .map(|(t, c)| format!("#{}={}", t, c))
        .collect::<Vec<_>>()
        .join("\n");
    pack(out.into_bytes())
}

// ---------- Composer text analysis ----------
// output: words=X,tags=Y,mentions=Z,links=W,chars=C
#[no_mangle]
pub extern "C" fn analyze(data_ptr: *const u8, data_len: usize) -> u64 {
    let data = unsafe { read_str(data_ptr, data_len) };
    let words = data.split_whitespace().count();
    let tags = data.matches('#').count();
    let mentions = data.matches('@').count();
    let links = data.matches("http").count();
    pack(format!("words={},tags={},mentions={},links={},chars={}", words, tags, mentions, links, data.chars().count()).into_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fuzzy_finds_and_ranks() {
        assert!(fuzzy_score("poll", "best poll ever") > fuzzy_score("poll", "nothing here"));
        assert!(fuzzy_score("cmnty", "community") > 0); // subsequence
    }

    #[test]
    fn trending_prefers_fresh_engagement() {
        let fresh = (10.0f64 * 3.0 + 2.0 * 5.0 + 1.0) / (1.0f64 + 2.0).powf(1.25);
        let stale = (10.0f64 * 3.0 + 2.0 * 5.0 + 1.0) / (100.0f64 + 2.0).powf(1.25);
        assert!(fresh > stale);
    }
}
