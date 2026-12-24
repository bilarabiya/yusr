use std::collections::BTreeMap;
use std::fmt::Write;

use yusr_core::{fold, Mode};

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../");

fn letters(mode: Mode) -> Vec<(char, String)> {
    let blocks = [0x0600..=0x06FF, 0x0750..=0x077F, 0x0870..=0x08FF, 0x200B..=0x200F, 0x202A..=0x202E, 0x2060..=0x2069, 0xFB50..=0xFEFF];
    let mut found = Vec::new();
    for c in blocks.into_iter().flatten().filter_map(char::from_u32) {
        let folded = fold(&format!("ب{c}ب"), mode);
        let Some(middle) = folded.strip_prefix('ب').and_then(|f| f.strip_suffix('ب')) else { continue };
        if middle.trim() == middle && middle.chars().all(|m| m.is_alphanumeric() || m == ' ') {
            found.push((c, middle.to_string()));
        }
    }
    found
}

fn changed() -> impl Iterator<Item = (char, String)> {
    letters(Mode::Forgiving).into_iter().filter(|(c, to)| !to.chars().eq([*c]))
}

fn table(mode: Mode) -> String {
    let mut same: BTreeMap<String, String> = BTreeMap::new();
    let mut dropped = String::new();
    for (c, to) in letters(mode) {
        if to.is_empty() {
            dropped.push(c);
        } else if to.chars().count() == 1 || ('\u{FEF5}'..='\u{FEFC}').contains(&c) || c == 'ﷲ' {
            same.entry(to).or_default().push(c);
        }
    }
    let mut out = String::from("{\n    dropped = \"");
    let escaped = |s: &str| {
        s.chars().fold(String::new(), |mut o, c| {
            write!(o, "\\u{{{:x}}}", c as u32).unwrap();
            o
        })
    };
    out += &escaped(&dropped);
    out += "\",\n    same = {\n";
    for (key, chars) in same.iter().filter(|(k, v)| k != v) {
        writeln!(out, "      [\"{}\"] = \"{}\",", escaped(key), escaped(chars)).unwrap();
    }
    out + "    },\n  }"
}

fn lua() -> String {
    format!("return {{\n  forgiving = {},\n  strict = {},\n}}\n", table(Mode::Forgiving), table(Mode::Strict))
}

fn c() -> String {
    let mut out = String::from("typedef struct {\n\tlong from;\n\tconst char *to;\n} Fold;\n\nstatic const Fold folds[] = {\n");
    for (from, to) in changed() {
        let bytes = to.bytes().fold(String::new(), |o, b| o + &format!("\\{b:03o}"));
        writeln!(out, "\t{{ 0x{:04X}, \"{bytes}\" }},", from as u32).unwrap();
    }
    out + "};\n"
}

fn go() -> String {
    let (shapes, plain): (Vec<_>, Vec<_>) = changed().partition(|(c, _)| *c >= '\u{FB50}' && *c < '\u{FEFF}');
    let mut out = String::from("package algo\n\nvar arabicPlain = map[rune]string{\n");
    for (from, to) in plain {
        writeln!(out, "\t0x{:04X}: {to:?},", from as u32).unwrap();
    }
    out += "}\n\nvar arabicShapes = map[rune]string{\n";
    for (from, to) in shapes {
        writeln!(out, "\t0x{:04X}: {to:?},", from as u32).unwrap();
    }
    out + "}\n"
}

#[test]
fn every_program_uses_the_same_letters() {
    for (path, want) in [("lua/yusr/letters.lua", lua()), ("letters/fold.h", c()), ("letters/arabic_letters.go", go())] {
        let path = format!("{ROOT}{path}");
        if std::env::var_os("YUSR_WRITE").is_some() {
            std::fs::write(&path, &want).unwrap();
        }
        assert!(std::fs::read_to_string(&path).unwrap_or_default() == want, "run YUSR_WRITE=1 cargo test -p yusr-core --test letters");
    }
}

fn ranges(chars: &[char]) -> String {
    let mut found: Vec<(u32, u32)> = Vec::new();
    for c in chars.iter().map(|c| *c as u32) {
        match found.last_mut() {
            Some(last) if last.1 + 1 == c => last.1 = c,
            _ => found.push((c, c)),
        }
    }
    format!("&{found:?}")
}

fn filter(mode: Mode) -> String {
    let (mut gone, mut several, mut same) = (Vec::new(), Vec::new(), Vec::new());
    for c in '\0'..=char::MAX {
        let folded = fold(&format!("ب{c}ب"), mode);
        let middle = folded.strip_prefix('ب').and_then(|f| f.strip_suffix('ب')).unwrap();
        let mut letters = middle.chars();
        match (letters.next(), letters.next()) {
            (None, _) => gone.push(c),
            (Some(to), None) if to != c && to != ' ' => same.push((c as u32, to as u32)),
            (Some(_), None) => {}
            _ => several.push(c),
        }
    }
    format!("Table {{\n    gone: {},\n    several: {},\n    same: &{same:?},\n}}", ranges(&gone), ranges(&several))
}

#[test]
fn the_quick_filter_uses_the_same_letters() {
    let path = format!("{ROOT}crates/core/src/table.inc");
    let table = |name, mode| format!("static {name}: Table = {};\n", filter(mode));
    let want = table("FORGIVING", Mode::Forgiving) + &table("STRICT", Mode::Strict);
    if std::env::var_os("YUSR_WRITE").is_some() {
        std::fs::write(&path, &want).unwrap();
    }
    assert!(std::fs::read_to_string(&path).unwrap_or_default() == want, "run YUSR_WRITE=1 cargo test -p yusr-core --test letters");
}
