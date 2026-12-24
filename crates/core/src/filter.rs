use unicode_normalization::char::decompose_canonical;

use crate::Mode;

const LONGEST: usize = 24;

struct Table {
    gone: &'static [(u32, u32)],
    several: &'static [(u32, u32)],
    same: &'static [(u32, u32)],
}

include!("table.inc");

fn written(table: &'static Table, letter: u32) -> impl Iterator<Item = u32> {
    table.same.iter().filter(move |(_, to)| *to == letter).map(|(from, _)| *from).chain([letter])
}

fn first(c: u32) -> u32 {
    let mut first = None;
    if let Some(c) = char::from_u32(c) {
        decompose_canonical(c, |d| first = first.or(Some(d as u32)));
    }
    first.unwrap_or(c)
}

fn class(chars: impl IntoIterator<Item = (u32, u32)>) -> String {
    chars.into_iter().fold(String::from("["), |out, (a, b)| out + &format!("\\x{{{a:x}}}-\\x{{{b:x}}}")) + "]"
}

pub(crate) fn pattern(key: &str, mode: Mode) -> Option<String> {
    let table = match mode {
        Mode::Forgiving => &FORGIVING,
        Mode::Strict => &STRICT,
    };
    let run = key.split(|c: char| !c.is_alphanumeric()).max_by_key(|r| r.chars().count()).filter(|r| !r.is_empty())?;
    let gone = class(table.gone.iter().copied()) + "*";
    let letters: Vec<String> = run
        .chars()
        .take(LONGEST)
        .map(|c| {
            let mut all: Vec<u32> = written(table, c as u32).collect();
            let bases: Vec<u32> = all.iter().map(|x| first(*x)).filter(|b| !all.contains(b)).collect();
            all.extend(bases.into_iter().flat_map(|b| written(&STRICT, b)));
            all.sort_unstable();
            all.dedup();
            class(all.into_iter().map(|c| (c, c)))
        })
        .collect();
    Some(format!("{}|{}", letters.join(&gone), class(table.several.iter().copied())))
}
