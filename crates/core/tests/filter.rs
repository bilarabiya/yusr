use proptest::prelude::*;
use regex::Regex;
use yusr_core::{fold, Mode, Query};

const MODES: [Mode; 2] = [Mode::Forgiving, Mode::Strict];

fn never_misses(query: &str, text: &str) {
    for mode in MODES {
        let q = Query::new(query, mode, false);
        let Some(pattern) = q.pattern() else { continue };
        if !q.find(text).is_empty() {
            assert!(Regex::new(&pattern).unwrap().is_match(text), "{query:?} in {text:?} {mode:?}");
        }
    }
}

#[test]
fn every_letter_passes() {
    for mode in MODES {
        let mut patterns = std::collections::HashMap::new();
        for c in '\0'..=char::MAX {
            let text = format!("ب{c}ب");
            let folded = fold(&text, mode);
            if folded.contains(|x: char| !x.is_alphanumeric()) || (!('\u{590}'..='\u{8FF}').contains(&c) && folded == text) {
                continue;
            }
            let filter =
                patterns.entry(folded).or_insert_with_key(|key| Regex::new(&Query::new(key, mode, false).pattern().unwrap()).unwrap());
            assert!(filter.is_match(&text), "{c:?} {mode:?}");
        }
    }
}

#[test]
fn letters_joined_with_a_mark_pass() {
    for (query, text) in [
        ("ا", "ا\u{653}"),
        ("آ", "ا\u{653}"),
        ("آ", "\u{fe8d}\u{64e}\u{653}"),
        ("ئ", "ي\u{654}"),
        ("ۓ", "\u{6d2}\u{654}"),
        ("ۂ", "\u{6c1}\u{654}"),
        ("ؤ", "و\u{654}"),
    ] {
        never_misses(query, text);
        assert!(!Query::new(query, Mode::Strict, false).find(text).is_empty() || query == "ا", "{query:?} {text:?}");
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(20000))]

    #[test]
    fn never_misses_a_place(
        text in "[اأإآٱبةهىيئےۓہۂؤوكکلﻻﻼﺳﷲﷺﱞﹷءًَّٕٓٔۧـ٠٢2٫٬.,% \u{200b}-\u{200f}\u{202b}\u{ad}\u{feff}a-cA-CéÉİßſK\u{301}\u{307}]{1,14}",
        from in 0usize..14,
        size in 1usize..6,
        other in "[اأآبةهىيئےۓۂلءّٕٓٔ٢2 aAéi]{1,4}",
    ) {
        let query: String = text.chars().skip(from).take(size).collect();
        never_misses(&query, &text);
        never_misses(&other, &text);
        for mode in MODES {
            never_misses(&fold(&query, mode), &text);
        }
    }
}
