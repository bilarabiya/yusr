# Yusr first version, build plan

**Goal:** correct Arabic search in the terminal and in SQLite, from one shared core.

**Design:** `docs/design/2026-12-23-yusr-first-version.md`

**Tools:** Rust, nass =0.4.1, ignore, encoding_rs, lexopt, serde_json, libsqlite3-sys, proptest.

## Rules for every step

1. Yusr only reads. It never changes a searched file.
2. Every reported position is a byte range in the original text, on letter boundaries.
3. Only `crates/core` uses nass.
4. MIT license. Arabic documentation first, then English.
5. Write the test, see it fail, write the code, see it pass, commit.

## Details the design left open

1. Letter case is ignored in both modes. Accents on Latin letters are ignored in forgiving mode, so other languages are not worse off than with SQLite's own tokenizer.
2. Matches are coloured in a terminal. Piped output is the plain original line, so scripts get unchanged text.
3. With no path, piped input is searched. Otherwise the current folder is.

## Step 1: core

Files: `crates/core/src/lib.rs`, `crates/core/tests/`, `tests/words/pairs.tsv`

1. `enum Mode { Forgiving, Strict }`
2. `fold(text: &str, mode: Mode) -> String`
3. `Query::new(words: &str, mode: Mode, whole_word: bool) -> Query`, `Query::find(&self, text: &str) -> Vec<Range<usize>>`
4. `words(text: &str, mode: Mode, each: impl FnMut(&str, Range<usize>) -> bool)`, which stops when `each` returns false
5. Tests: the shared pairs in both modes, exact positions, punctuation only searches, random text.

## Step 2: the yusr command

Files: `crates/cli/src/main.rs`, `args.rs`, `messages.rs`, `read.rs`, `crates/cli/tests/cli.rs`

1. `read::decode(bytes: Vec<u8>) -> Option<String>`: UTF-8, UTF-16 with a mark, Windows 1256, or nothing for binary.
2. Options: `--word`, `--strict`, `--count`, `--files`, `--json`, `--no-color`, `--all`, `--help`, `--version`.
3. Tests run the real program: matches, exit codes, ignored files, encodings, JSON, piped input, closed pipe.

## Step 3: the SQLite extension

Files: `crates/sqlite/src/lib.rs`, `crates/sqlite/tests/extension.rs`

1. Entry point `sqlite3_yusr_init`, tokenizer `yusr` with the optional word `strict`, function `yusr_normalize(text [, 'strict'])`.
2. Tests load the built file into the system `sqlite3`: the four failures from the design, `highlight()`, prefix search, strict mode, wrong options, empty and NULL values.

## Step 4: guide and final checks

README in Arabic then English, LICENSE, a comparison with `grep` on English text, formatting and lint.

## Inputs most likely to cause trouble

1. A file that is not valid text, or is cut in the middle of a letter: no crash.
2. A match that ends in diacritics: the marks belong to the match.
3. "ﷺ" and "ﻻ", where one letter becomes several: positions stay whole.
4. A search with only punctuation or only diacritics: exact search, never "everything matches".
5. Output closed early, as in `yusr word | head`: a quiet stop.
