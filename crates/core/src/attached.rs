use std::collections::HashSet;
use std::sync::LazyLock;

use crate::{fold, Mode};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Drop {
    Article,
    All,
}

const NOT_AFTER_ARTICLE: [&str; 6] = ["له", "ذي", "تي", "لي", "ان", "ذين"];

const SHORTEST_AFTER_LETTER: usize = 4;

type Words = LazyLock<HashSet<&'static str>>;

static WHOLE: Words = LazyLock::new(|| include_str!("words/whole.txt").lines().collect());
static SHORT: Words = LazyLock::new(|| include_str!("words/short.txt").lines().collect());
static JOINED: Words = LazyLock::new(|| include_str!("words/joined.txt").lines().collect());

fn after_article<'a>(word: &'a str, letters: &[char]) -> Vec<&'a str> {
    let joined = word
        .strip_prefix(['و', 'ف'])
        .filter(|r| r.starts_with("ال") || r.starts_with("لل") || r.strip_prefix(['ب', 'ك']).is_some_and(|x| x.starts_with("ال")));
    let rest = joined.unwrap_or(word);
    let inner = rest.strip_prefix(['ب', 'ك']).filter(|r| r.starts_with("ال")).unwrap_or(rest);
    let (bare, doubled) = match (inner.strip_prefix("ال"), inner.strip_prefix("لل")) {
        (Some(r), _) => {
            let alef = word[..word.len() - inner.len()].chars().count();
            if !matches!(letters.get(alef), Some('ا' | 'ٱ')) {
                return Vec::new();
            }
            (r, None)
        }
        (_, Some(r)) => (r, Some(&inner['ل'.len_utf8()..])),
        _ => return Vec::new(),
    };
    let plain = inner.len() == word.len();
    let shortest = if plain { 2 } else { 3 };
    if bare.chars().count() < shortest || NOT_AFTER_ARTICLE.contains(&bare) {
        return Vec::new();
    }
    std::iter::once(bare).chain(doubled).collect()
}

fn after_letter<'a>(word: &'a str, letters: &[char]) -> Option<&'a str> {
    let rest = word.strip_prefix(letters)?;
    let known = rest.chars().count() >= SHORTEST_AFTER_LETTER || SHORT.contains(rest) || JOINED.contains(word);
    (known && !WHOLE.contains(word)).then_some(rest)
}

pub fn attached<'a>(word: &'a str, source: &str, drop: Drop) -> Vec<&'a str> {
    if !word.starts_with(['ا', 'و', 'ف', 'ب', 'ك', 'ل']) {
        return Vec::new();
    }
    let letters: Vec<char> = fold(source, Mode::Strict).chars().take(3).collect();
    let mut out = if WHOLE.contains(word) { Vec::new() } else { after_article(word, &letters) };
    if drop == Drop::Article || !out.is_empty() {
        return out;
    }
    let apart = matches!(letters[..], ['و', 'أ' | 'إ', _]);
    if let Some(rest) = word.strip_prefix('و').filter(|_| apart).or_else(|| after_letter(word, &['و', 'ف', 'ب', 'ك', 'ل'])) {
        out.push(rest);
        if word.starts_with(['و', 'ف']) {
            out.extend(after_letter(rest, &['ب', 'ك', 'ل']));
        }
    }
    out
}
