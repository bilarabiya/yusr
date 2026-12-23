use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

struct Place(PathBuf);

impl Place {
    fn new(name: &str) -> Self {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Place(dir)
    }
    fn put(&self, name: &str, bytes: impl AsRef<[u8]>) -> &Self {
        let p = self.0.join(name);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, bytes).unwrap();
        self
    }
    fn command(&self, args: &[&str]) -> Command {
        let mut c = Command::new(env!("CARGO_BIN_EXE_yusr"));
        c.args(args).current_dir(&self.0).env("LC_ALL", "C").stdin(Stdio::null());
        c
    }
    fn run(&self, args: &[&str]) -> (i32, String) {
        answer(self.command(args).output().unwrap())
    }
}

fn answer(o: Output) -> (i32, String) {
    (o.status.code().unwrap(), String::from_utf8(o.stdout).unwrap())
}

#[test]
fn finds_arabic_however_it_was_written() {
    let p = Place::new("finds");
    p.put("notes/a.txt", "سطر\nثان\nذهب أَحْمَد إلى المكتبة\n").put("b.txt", "لا شيء\n");
    assert_eq!(p.run(&["احمد"]), (0, "notes/a.txt:3:ذهب أَحْمَد إلى المكتبة\n".into()));
    assert_eq!(p.run(&["احمد الي المكتبه", "notes/a.txt"]), (0, "ذهب أَحْمَد إلى المكتبة\n".into()));
    assert_eq!(p.run(&["--strict", "احمد"]).0, 1);
    assert_eq!(p.run(&["--word", "مكتبه"]).0, 1);
}

#[test]
fn counts_and_lists_files() {
    let p = Place::new("counts");
    p.put("a.txt", "علي\nعلى\nعلي علي\n").put("b.txt", "على\n");
    assert_eq!(p.run(&["-c", "علي"]), (0, "a.txt:3\nb.txt:1\n".into()));
    assert_eq!(p.run(&["-cs", "علي"]), (0, "a.txt:2\n".into()));
    assert_eq!(p.run(&["-l", "علي"]), (0, "a.txt\nb.txt\n".into()));
    assert_eq!(p.run(&["-c", "علي", "a.txt"]), (0, "3\n".into()));
}

#[test]
fn writes_json_with_exact_places() {
    let p = Place::new("json");
    p.put("a.txt", "قال أَحْمَد \"نعم\"\n");
    let (code, out) = p.run(&["--json", "احمد"]);
    let row: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!((code, row["line"].as_u64(), row["path"].as_str()), (0, Some(1), Some("a.txt")));
    let m = &row["matches"][0];
    let text = row["text"].as_str().unwrap();
    assert_eq!(&text[m["start"].as_u64().unwrap() as usize..m["end"].as_u64().unwrap() as usize], "أَحْمَد");
}

#[test]
fn reads_old_encodings_and_skips_binary() {
    let p = Place::new("encodings");
    let old = encoding_rs::WINDOWS_1256.encode("منتديات أحمد").0.into_owned();
    let wide: Vec<u8> = [0xFF, 0xFE].into_iter().chain("أحمد".encode_utf16().flat_map(u16::to_le_bytes)).collect();
    let mut binary = "احمد".as_bytes().to_vec();
    binary.push(0);
    p.put("old.txt", old).put("wide.txt", wide).put("x.bin", binary).put("bom.txt", "\u{feff}احمد");
    p.put("cut.txt", &"احمد أ".as_bytes()[..10]);
    assert_eq!(p.run(&["-l", "احمد"]), (0, "bom.txt\ncut.txt\nold.txt\nwide.txt\n".into()));
}

#[test]
fn respects_gitignore_and_hidden_files_until_asked() {
    let p = Place::new("ignore");
    p.put(".gitignore", "skip.txt\n").put("skip.txt", "احمد").put(".secret", "احمد").put("a.txt", "احمد");
    assert_eq!(p.run(&["-l", "احمد"]).1, "a.txt\n");
    assert_eq!(p.run(&["-la", "احمد"]).1, ".secret\na.txt\nskip.txt\n");
    assert_eq!(p.run(&["-l", "احمد", "skip.txt"]).1, "skip.txt\n");
}

#[test]
fn reads_what_is_piped_and_stops_quietly() {
    let p = Place::new("pipe");
    let mut c = p.command(&["احمد"]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    c.stdin.take().unwrap().write_all("أحمد\nمحمد\n".as_bytes()).unwrap();
    assert_eq!(answer(c.wait_with_output().unwrap()), (0, "أحمد\n".into()));

    p.put("big.txt", "أحمد هنا\n".repeat(200_000));
    let mut c = p.command(&["احمد"]).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    drop(c.stdout.take());
    let o = c.wait_with_output().unwrap();
    assert_eq!((o.status.code(), o.stderr.len()), (Some(0), 0));
}

#[test]
fn says_what_is_wrong() {
    let p = Place::new("wrong");
    p.put("a.txt", "احمد\n");
    assert_eq!(p.run(&[]).0, 2);
    assert_eq!(p.run(&[""]).0, 2);
    assert_eq!(p.run(&["--nope", "x"]).0, 2);
    assert_eq!(p.run(&["احمد", "missing.txt", "a.txt"]), (2, "a.txt:1:احمد\n".into()));
    let ar = p.command(&["--help"]).env("LC_ALL", "ar_EG.UTF-8").output().unwrap();
    assert!(answer(ar).1.starts_with("يُسر"));
    assert!(p.run(&["--help"]).1.starts_with("yusr: search"));
}

#[test]
fn agrees_with_grep_on_plain_english() {
    let p = Place::new("english");
    let text = include_str!("../../../LICENSE");
    p.put("a.txt", text);
    for word in ["software", "the", "copyright", "zebra"] {
        let g = Command::new("grep").args(["-i", word, "a.txt"]).current_dir(&p.0).output().unwrap();
        assert_eq!(p.run(&[word, "a.txt"]), answer(g), "{word}");
        let g = Command::new("grep").args(["-iw", word, "a.txt"]).current_dir(&p.0).output().unwrap();
        assert_eq!(p.run(&["-w", word, "a.txt"]), answer(g), "{word}");
    }
}

#[test]
fn searches_names() {
    let p = Place::new("names");
    p.put("تقرير أحمد.pdf", "x").put("صور/أَحْمَد_1.png", "x").put("b.txt", "احمد").put(".احمد", "x").put("Notes 2004.md", "");
    let both = "تقرير أحمد.pdf\nصور/أَحْمَد_1.png\n";
    assert_eq!(p.run(&["--names", "احمد"]), (0, both.into()));
    assert_eq!(p.run(&["-n", "احمد تقرير"]), (0, "تقرير أحمد.pdf\n".into()));
    assert_eq!(p.run(&["-n", "احمد .pdf"]), (0, "تقرير أحمد.pdf\n".into()));
    assert_eq!(p.run(&["-n", "notes ٢٠٠٤"]), (0, "Notes 2004.md\n".into()));
    assert_eq!(p.run(&["-ns", "احمد"]), (1, String::new()));
    assert_eq!(p.run(&["-nc", "احمد"]), (0, "2\n".into()));
    assert_eq!(p.run(&["-nac", "احمد"]), (0, "3\n".into()));
    assert_eq!(p.run(&["-nc", ""]), (0, "4\n".into()));
    assert_eq!(p.run(&["-n", "صور", "صور"]), (1, String::new()));
    assert_eq!(p.run(&["-n", "احمد", "صور/"]), (0, "صور/أَحْمَد_1.png\n".into()));
    assert_eq!(p.run(&["-n", "احمد", "صور/أَحْمَد_1.png"]), (0, "صور/أَحْمَد_1.png\n".into()));
    assert_eq!(p.run(&["-n", "احمد", "missing"]).0, 2);
    let (_, out) = p.run(&["-n", "--json", "حمد احم", "صور"]);
    let row: serde_json::Value = serde_json::from_str(&out).unwrap();
    let m = &row["matches"];
    assert_eq!(m.as_array().unwrap().len(), 1);
    let place = m[0]["start"].as_u64().unwrap() as usize..m[0]["end"].as_u64().unwrap() as usize;
    assert_eq!(&row["path"].as_str().unwrap()[place], "أَحْمَد");
}
