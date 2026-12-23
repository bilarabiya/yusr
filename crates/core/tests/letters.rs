use std::collections::BTreeMap;
use std::fmt::Write;

use yusr_core::{fold, Mode};

const PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../lua/yusr/letters.lua");

fn table(mode: Mode) -> String {
    let blocks = [0x0600..=0x06FF, 0x0750..=0x077F, 0x0870..=0x08FF, 0x200B..=0x200F, 0x202A..=0x202E, 0x2060..=0x2069, 0xFB50..=0xFEFF];
    let mut same: BTreeMap<String, String> = BTreeMap::new();
    let mut dropped = String::new();
    for c in blocks.into_iter().flatten().filter_map(char::from_u32) {
        let folded = fold(&format!("ب{c}ب"), mode);
        let Some(middle) = folded.strip_prefix('ب').and_then(|f| f.strip_suffix('ب')) else { continue };
        if middle.is_empty() {
            dropped.push(c);
        } else if middle.chars().all(char::is_alphanumeric)
            && (middle.chars().count() == 1 || ('\u{FEF5}'..='\u{FEFC}').contains(&c) || c == 'ﷲ')
        {
            same.entry(middle.to_string()).or_default().push(c);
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

#[test]
fn neovim_uses_the_same_letters() {
    let want = format!("return {{\n  forgiving = {},\n  strict = {},\n}}\n", table(Mode::Forgiving), table(Mode::Strict));
    if std::env::var_os("YUSR_WRITE").is_some() {
        std::fs::write(PATH, &want).unwrap();
    }
    assert!(std::fs::read_to_string(PATH).unwrap_or_default() == want, "run YUSR_WRITE=1 cargo test -p yusr-core --test letters");
}
