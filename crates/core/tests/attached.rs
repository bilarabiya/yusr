use proptest::prelude::*;
use yusr_core::{attached, fold, words, Drop, Mode};

fn parts(word: &str, drop: Drop) -> Vec<String> {
    attached(&fold(word, Mode::Forgiving), word, drop).into_iter().map(str::to_string).collect()
}

#[test]
fn shared_list() {
    for line in include_str!("../../../tests/words/attached.tsv").lines() {
        let p: Vec<&str> = line.split('\t').collect();
        let got = parts(p[1], Drop::All);
        assert_eq!(got.contains(&fold(p[2], Mode::Forgiving)), p[0] == "yes", "{line}: {got:?}");
    }
}

#[test]
fn a_search_only_loses_its_article() {
    assert_eq!(parts("بالمكتبة", Drop::Article), ["مكتبه"]);
    assert!(parts("ومجتمع", Drop::Article).is_empty());
    assert!(parts("بعنوان", Drop::Article).is_empty());
}

#[test]
fn copes_with_short_and_odd_words() {
    for w in ["", "ا", "ال", "لل", "و", "وال", "بال", "ﷺ", "ءال", "و中", "٢٠٠٤", "aال"] {
        assert!(parts(w, Drop::All).is_empty(), "{w}");
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 5000, failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn what_is_left_is_always_the_end_of_the_word(t in "[والبكلفأءة\u{64e}ﷺ中é a-c]{0,12}") {
        words(&t, Mode::Forgiving, |w, place| {
            let all = attached(w, &t[place.clone()], Drop::All);
            assert!(all.iter().all(|r| r.len() < w.len() && !r.is_empty() && (w.ends_with(r))));
            assert!(attached(w, &t[place], Drop::Article).iter().all(|r| all.contains(r)));
            true
        });
    }
}
