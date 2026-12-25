use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

fn library() -> &'static PathBuf {
    static BUILT: OnceLock<PathBuf> = OnceLock::new();
    BUILT.get_or_init(|| {
        let target = Path::new(env!("CARGO_TARGET_TMPDIR")).join("extension");
        let done = Command::new(env!("CARGO")).args(["build", "-q", "-p", "yusr-sqlite", "--target-dir"]).arg(&target).status().unwrap();
        assert!(done.success());
        target.join("debug/libyusr")
    })
}

fn sql(script: &str) -> (bool, String) {
    let load = format!(".load {}", library().display());
    let o = Command::new("sqlite3").args(["-batch", "-bail", ":memory:", "-cmd", &load, script]).output().unwrap();
    let text = if o.status.success() { o.stdout } else { o.stderr };
    (o.status.success(), String::from_utf8(text).unwrap().trim_end().to_string())
}

fn ok(script: &str) -> String {
    let (good, text) = sql(script);
    assert!(good, "{text}");
    text
}

const NOTES: &str = "CREATE VIRTUAL TABLE n USING fts5(b, tokenize='yusr');
INSERT INTO n VALUES ('ذهب أَحْمَدُ إلى المكتبة'), ('مُحَمَّد'), ('قرأ ٢٠٠٤'), ('محمد ﷺ نبي'), ('Hello, Café');";

fn hits(word: &str) -> String {
    ok(&format!("{NOTES} SELECT group_concat(rowid) FROM n WHERE n MATCH '{word}';"))
}

#[test]
fn finds_what_sqlite_missed() {
    assert_eq!(hits("احمد"), "1");
    assert_eq!(hits("المكتبه"), "1");
    assert_eq!(hits("محمد"), "2,4");
    assert_eq!(hits("2004"), "3");
    assert_eq!(hits("cafe"), "5");
    assert_eq!(hits("كتاب"), "");
}

#[test]
fn searches_phrases_prefixes_and_several_words() {
    assert_eq!(hits("\"احمد الي المكتبه\""), "1");
    assert_eq!(hits("المكت*"), "1");
    assert_eq!(hits("المكتبه ذهب"), "1");
    assert_eq!(hits("محمد NOT نبي"), "2");
}

#[test]
fn highlights_the_original_text() {
    let q = |w: &str| ok(&format!("{NOTES} SELECT highlight(n, 0, '[', ']') FROM n WHERE n MATCH '{w}';"));
    assert_eq!(q("احمد"), "ذهب [أَحْمَدُ] إلى المكتبة");
    assert_eq!(q("\"صلى الله عليه وسلم\""), "محمد [ﷺ] نبي");
}

#[test]
fn strict_keeps_letters_apart() {
    let table = "CREATE VIRTUAL TABLE s USING fts5(b, tokenize='yusr strict'); INSERT INTO s VALUES ('علَى'), ('علي');";
    assert_eq!(ok(&format!("{table} SELECT group_concat(rowid) FROM s WHERE s MATCH 'على';")), "1");
}

#[test]
fn refuses_unknown_options() {
    let (good, why) = sql("CREATE VIRTUAL TABLE s USING fts5(b, tokenize='yusr wrong');");
    assert!(!good && why.contains("tokenizer"), "{why}");
    let (good, why) = sql("SELECT yusr_normalize('أ', 'wrong');");
    assert!(!good && why.contains("strict"), "{why}");
}

#[test]
fn normalizes_ordinary_values() {
    assert_eq!(ok("SELECT yusr_normalize('أَحْمَد') = yusr_normalize('احمد');"), "1");
    assert_eq!(ok("SELECT yusr_normalize('أَحْمَد', 'strict');"), "أحمد");
    assert_eq!(ok("SELECT yusr_normalize(NULL) IS NULL, yusr_normalize('') = '', yusr_normalize(12);"), "1|1|12");
    assert_eq!(ok("CREATE TABLE t(a); CREATE INDEX i ON t(yusr_normalize(a)); INSERT INTO t VALUES ('مكتبة'); SELECT a FROM t WHERE yusr_normalize(a) = yusr_normalize('مكتبه');"), "مكتبة");
}

#[test]
fn survives_empty_and_damaged_text() {
    let s = "CREATE VIRTUAL TABLE d USING fts5(b, tokenize='yusr'); INSERT INTO d VALUES (NULL), (''), (CAST(x'D8A7D8' AS TEXT)), (CAST(x'FFD8A7D8ADD985D8AF' AS TEXT)), ('؟!');";
    assert_eq!(
        ok(&format!("{s} SELECT rowid || highlight(d, 0, '[', ']') = 4 || CAST(x'FF' AS TEXT) || '[احمد]' FROM d WHERE d MATCH 'أحمد';")),
        "1"
    );
    assert_eq!(ok(&format!("{s} INSERT INTO d(d) VALUES ('integrity-check'); SELECT count(*) FROM d;")), "5");
}

#[test]
fn finds_words_with_attached_letters() {
    let table = "CREATE VIRTUAL TABLE p USING fts5(b, tokenize='yusr');
    INSERT INTO p VALUES ('في الْمَكْتَبَةِ الكبيرة'), ('مكتبة'), ('وبالمكتبة'), ('للمكتبة'), ('مجتمع ومكتبات'), ('بطاقة'), ('الله');";
    let q = |w: &str| ok(&format!("{table} SELECT group_concat(rowid) FROM p WHERE p MATCH '{w}';"));
    for w in ["مكتبة", "المكتبة", "بالمكتبة"] {
        assert_eq!(q(w), "1,2,3,4", "{w}");
    }
    assert_eq!(q("مكتبات"), "5");
    assert_eq!(q("مكتب*"), "1,2,3,4,5");
    assert_eq!(q("\"في مكتبة\""), "1");
    assert_eq!(q("طاقة"), "");
    assert_eq!(q("له"), "");
    assert_eq!(ok(&format!("{table} SELECT highlight(p, 0, '[', ']') FROM p WHERE p MATCH 'مكتبة كبيرة';")), "في [الْمَكْتَبَةِ] [الكبيرة]");
    assert_eq!(ok(&format!("{table} INSERT INTO p(p) VALUES ('integrity-check'); DELETE FROM p WHERE rowid = 1; INSERT INTO p(p) VALUES ('integrity-check'); SELECT count(*) FROM p WHERE p MATCH 'مكتبة';")), "3");
}

#[test]
fn separates_only_letters_that_are_attached() {
    let table = "CREATE VIRTUAL TABLE p USING fts5(b, tokenize='yusr');
    INSERT INTO p VALUES ('وقال لهم'), ('لمدة عام'), ('بسبب المطر'), ('برنامج جديد'), ('سفينة بحرية'), ('وأحد الناس'), ('واحد فقط'), ('ولمدة شهر');";
    let q = |w: &str| ok(&format!("{table} SELECT group_concat(rowid) FROM p WHERE p MATCH '{w}';"));
    for (word, rows) in
        [("قال", "1"), ("مدة", "2,8"), ("لمدة", "2,8"), ("سبب", "3"), ("برنامج", "4"), ("رنامج", ""), ("حرية", ""), ("أحد", "6")]
    {
        assert_eq!(q(word), rows, "{word}");
    }
}
