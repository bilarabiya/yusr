use yusr_core::Mode;
use yusr_web::places;

#[test]
fn counts_the_way_browsers_do() {
    let text = "😀 أَحْمَد\nلا شيء\n😀😀 احمد وأحمد";
    let units: Vec<u16> = text.encode_utf16().collect();
    let got: Vec<String> = places(text, "احمد", Mode::Forgiving, false)
        .chunks(2)
        .map(|p| String::from_utf16(&units[p[0] as usize..p[1] as usize]).unwrap())
        .collect();
    assert_eq!(got, ["أَحْمَد", "احمد", "أحمد"]);
}

#[test]
fn does_not_join_two_blocks() {
    assert!(places("ذهب\nأحمد", "ذهب احمد", Mode::Forgiving, false).is_empty());
    assert_eq!(places("ذهب أحمد", "ذهب احمد", Mode::Forgiving, false), [0, 8]);
}
