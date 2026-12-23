use proptest::prelude::*;
use yusr_core::{fold, words, Mode, Query};

const PAIRS: &str = include_str!("../../../tests/words/pairs.tsv");

fn found(text: &str, needle: &str, mode: Mode, whole: bool) -> Vec<String> {
    Query::new(needle, mode, whole)
        .find(text)
        .into_iter()
        .map(|r| text[r].to_string())
        .collect()
}

fn listed(text: &str, mode: Mode) -> Vec<(String, String)> {
    let mut out = Vec::new();
    words(text, mode, |w, r| {
        out.push((w.to_string(), text[r].to_string()));
        true
    });
    out
}

#[test]
fn shared_pairs() {
    for line in PAIRS.lines() {
        let p: Vec<&str> = line.split('\t').collect();
        let (forgiving, strict) = match p[0] {
            "both" => (true, true),
            "forgiving" => (true, false),
            "neither" => (false, false),
            other => panic!("{other}"),
        };
        for (mode, want) in [(Mode::Forgiving, forgiving), (Mode::Strict, strict)] {
            assert_eq!(fold(p[1], mode) == fold(p[2], mode), want, "{line} {mode:?}");
            assert_eq!(!found(p[1], p[2], mode, true).is_empty(), want, "{line} {mode:?}");
        }
    }
}

#[test]
fn a_match_is_the_original_text_with_its_marks() {
    let t = "ذهب أَحْمَدُ إلى المكتبة";
    assert_eq!(found(t, "احمد", Mode::Forgiving, false), ["أَحْمَدُ"]);
    assert_eq!(found(t, "أحمد", Mode::Strict, false), ["أَحْمَدُ"]);
    assert!(found(t, "احمد", Mode::Strict, false).is_empty());
}

#[test]
fn looks_inside_words_unless_told_not_to() {
    let t = "في المكتبة مكتبة";
    assert_eq!(found(t, "مكتبه", Mode::Forgiving, false).len(), 2);
    assert_eq!(found(t, "مكتبه", Mode::Forgiving, true), ["مكتبة"]);
    assert_eq!(found("a word, (word) swords", "word", Mode::Strict, true).len(), 2);
}

#[test]
fn one_letter_that_becomes_several_stays_whole() {
    assert_eq!(found("محمد ﷺ نبي", "الله", Mode::Forgiving, false), ["ﷺ"]);
    assert_eq!(found("ﻻ", "ا", Mode::Strict, false), ["ﻻ"]);
}

#[test]
fn searches_that_fold_to_nothing_are_exact() {
    assert_eq!(found("ما هذا؟ نعم", "؟", Mode::Forgiving, false), ["؟"]);
    assert_eq!(found("بيتٌ", "\u{64c}", Mode::Strict, false), ["\u{64c}"]);
    assert!(found("نص", "؟", Mode::Forgiving, false).is_empty());
    assert!(found("نص", "", Mode::Forgiving, false).is_empty());
}

#[test]
fn punctuation_is_a_space_only_when_forgiving() {
    assert_eq!(found("a.b", "a b", Mode::Forgiving, false), ["a.b"]);
    assert!(found("a.b", "a b", Mode::Strict, false).is_empty());
    assert_eq!(found("f(x)", "f(", Mode::Strict, false), ["f("]);
}

#[test]
fn lists_words_with_their_places() {
    let got = listed("قرأ أَحْمَدُ، ٣ كُتب!", Mode::Forgiving);
    let want = [("قرا", "قرأ"), ("احمد", "أَحْمَدُ"), ("3", "٣"), ("كتب", "كُتب")];
    assert_eq!(got, want.map(|(a, b)| (a.to_string(), b.to_string())));
    assert_eq!(listed("(Hello, World)", Mode::Strict).len(), 2);
}

#[test]
fn stops_listing_when_asked() {
    let mut n = 0;
    words("a b c", Mode::Forgiving, |_, _| {
        n += 1;
        n < 2
    });
    assert_eq!(n, 2);
}

fn text() -> impl Strategy<Value = String> {
    let piece = prop_oneof![
        any::<char>().prop_map(|c| c.to_string()),
        prop::sample::select(vec![
            "أ", "ا", "ة", "ه", "ى", "ي", "ء", "ؤ", "\u{64e}", "\u{651}", "\u{640}", "\u{200d}", "\u{200c}", "\u{654}",
            "ﷺ", "ﻻ", "﷽", "٣", " ", "،", "é", "e\u{301}", "İ", "ß", "\n",
        ])
        .prop_map(str::to_string),
    ];
    prop::collection::vec(piece, 0..24).prop_map(|v| v.concat())
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 4000, failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn every_place_is_real_and_in_order(t in text()) {
        for mode in [Mode::Forgiving, Mode::Strict] {
            let mut last = 0;
            words(&t, mode, |w, r| {
                assert!(!w.is_empty() && r.start < r.end);
                assert!(t.get(r.clone()).is_some());
                assert!(r.start >= last);
                last = r.start;
                true
            });
        }
    }

    #[test]
    fn every_match_really_is_what_was_asked(t in text(), a in 0usize..24, n in 1usize..6) {
        let piece: String = t.chars().skip(a).take(n).collect();
        for mode in [Mode::Forgiving, Mode::Strict] {
            let key = fold(&piece, mode);
            for r in Query::new(&piece, mode, false).find(&t) {
                prop_assert!(t.get(r.clone()).is_some());
                if !key.is_empty() {
                    prop_assert!(fold(&t[r.clone()], mode).contains(&key), "{:?} in {:?}", piece, &t[r]);
                }
            }
        }
    }

    #[test]
    fn folding_twice_changes_nothing(t in text()) {
        for mode in [Mode::Forgiving, Mode::Strict] {
            let once = fold(&t, mode);
            prop_assert_eq!(fold(&once, mode), once.clone());
        }
    }
}
