mod attached;
mod filter;

use std::ops::Range;

use nass::{normalize_with_map, Level, Options};
use unicode_normalization::char::{decompose_canonical, is_combining_mark};

pub use attached::{attached, Drop};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    #[default]
    Forgiving,
    Strict,
}

#[derive(Default)]
struct Folded {
    text: String,
    start: Vec<u32>,
    end: Vec<u32>,
}

impl Folded {
    fn push(&mut self, c: char, start: u32, end: u32) {
        if c == ' ' && (self.text.is_empty() || self.text.ends_with(' ')) {
            return;
        }
        self.text.push(c);
        self.start.resize(self.text.len(), start);
        self.end.resize(self.text.len(), end);
    }

    fn stretch(&mut self, end: u32) {
        let width = self.text.chars().next_back().map_or(0, char::len_utf8);
        let from = self.end.len() - width;
        for e in &mut self.end[from..] {
            *e = (*e).max(end);
        }
    }

    fn trim(&mut self) {
        let len = self.text.trim_end_matches(' ').len();
        self.text.truncate(len);
        self.start.truncate(len);
        self.end.truncate(len);
    }

    fn source(&self, r: Range<usize>) -> Range<usize> {
        self.start[r.start] as usize..self.end[r.end - 1] as usize
    }
}

fn arabic_mark(c: char) -> bool {
    matches!(c, '\u{610}'..='\u{61A}' | '\u{64B}'..='\u{65F}' | '\u{670}' | '\u{6D6}'..='\u{6DC}' | '\u{6DF}'..='\u{6E8}'
        | '\u{6EA}'..='\u{6ED}' | '\u{897}'..='\u{89F}' | '\u{8CA}'..='\u{8E1}' | '\u{8E3}'..='\u{8FF}' | '\u{200C}' | '\u{200D}')
}

fn western_digit(c: char) -> char {
    match c {
        '\u{660}'..='\u{669}' => (b'0' + (c as u32 - 0x660) as u8) as char,
        '\u{6F0}'..='\u{6F9}' => (b'0' + (c as u32 - 0x6F0) as u8) as char,
        _ => c,
    }
}

fn accented_latin(c: char) -> bool {
    matches!(c, '\u{C0}'..='\u{24F}' | '\u{1E00}'..='\u{1EFF}')
}

fn fold_map(text: &str, mode: Mode) -> Folded {
    let mut out = Folded::default();
    if u32::try_from(text.len()).is_err() {
        return out;
    }
    let level = match mode {
        Mode::Forgiving => Level::Loose,
        Mode::Strict => Level::Clean,
    };
    let base = normalize_with_map(text, &Options::level(level));
    for (i, c) in base.text.char_indices() {
        let (start, end) = (base.start[i], base.end[i]);
        let dropped = match mode {
            Mode::Strict => arabic_mark(c),
            Mode::Forgiving => matches!(c, '\u{300}'..='\u{36F}'),
        };
        if dropped {
            out.stretch(end);
            continue;
        }
        for low in western_digit(c).to_lowercase() {
            if mode == Mode::Strict {
                out.push(low, start, end);
            } else if accented_latin(low) {
                decompose_canonical(low, |d| {
                    if !is_combining_mark(d) {
                        out.push(d, start, end);
                    }
                });
            } else if !matches!(low, '\u{300}'..='\u{36F}') {
                out.push(low, start, end);
            }
        }
    }
    out.trim();
    out
}

pub fn fold(text: &str, mode: Mode) -> String {
    fold_map(text, mode).text
}

pub fn words(text: &str, mode: Mode, mut each: impl FnMut(&str, Range<usize>) -> bool) {
    let folded = fold_map(text, mode);
    let mut from = None;
    let ends = folded.text.char_indices().chain([(folded.text.len(), ' ')]);
    for (i, c) in ends {
        match (c.is_alphanumeric(), from) {
            (true, None) => from = Some(i),
            (false, Some(s)) => {
                from = None;
                if !each(&folded.text[s..i], folded.source(s..i)) {
                    return;
                }
            }
            _ => {}
        }
    }
}

pub struct Query {
    exact: String,
    key: String,
    mode: Mode,
    whole_word: bool,
}

impl Query {
    pub fn new(words: &str, mode: Mode, whole_word: bool) -> Self {
        Query { exact: words.to_string(), key: fold(words, mode), mode, whole_word }
    }

    pub fn pattern(&self) -> Option<String> {
        filter::pattern(&self.key, self.mode)
    }

    pub fn find(&self, text: &str) -> Vec<Range<usize>> {
        if self.key.is_empty() {
            if self.exact.is_empty() {
                return Vec::new();
            }
            return text.match_indices(&self.exact).map(|(i, m)| i..i + m.len()).collect();
        }
        let folded = fold_map(text, self.mode);
        let mut out: Vec<Range<usize>> = Vec::new();
        let mut from = 0;
        while let Some(at) = folded.text[from..].find(&self.key) {
            let s = from + at;
            let e = s + self.key.len();
            let inside = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
            let cut = inside(folded.text[..s].chars().next_back()) || inside(folded.text[e..].chars().next());
            if self.whole_word && cut {
                from = s + folded.text[s..].chars().next().map_or(1, char::len_utf8);
                continue;
            }
            let r = folded.source(s..e);
            if out.last().is_none_or(|l| r.start >= l.end) {
                out.push(r);
            }
            from = e;
        }
        out
    }
}
