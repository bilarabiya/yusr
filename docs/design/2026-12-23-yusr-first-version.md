# Yusr (يُسر), first version

Status: approved and built on 2026-12-23.

## Why

Arabic can be typed almost everywhere, but in many programs it cannot be found again. The same word is written with or without hamza, diacritics, tatweel and Arabic digits, and most tools compare letters exactly.

Checked on 2026-12-23:

1. SQLite 3.55 full text search (`unicode61`, `remove_diacritics 2`) found nothing for `احمد` in "أحمد", `المكتبه` in "المكتبة", `محمد` in "مُحَمَّد", or `2004` in "٢٠٠٤".
2. `grep` missed the first three as well. The fourth was not tried.

Good normalizing libraries already exist. What is missing is the step that carries them into the programs people use. That step is Yusr.

## Goals

1. `yusr`, a terminal search command that finds Arabic however it was written, and shows the original text.
2. A SQLite extension that gives any app able to load it correct Arabic full text search.
3. Both give the same answer for the same word, because both use one core.
4. A core that later ports (browsers, PostgreSQL, editors) can reuse unchanged.

## Not in this version

1. Regular expressions, and replacing text.
2. Matching by root or plural ("كتاب" and "كتب").
3. Restoring diacritics, spelling correction, or anything that needs a language model.
4. Windows and macOS packages. The code should avoid Linux only choices, but only Linux is tested.

## What would make it a failure

1. Changing or damaging anyone's text. Yusr only reads.
2. Reporting a match at the wrong place in the original text.
3. Crashing on broken or non Arabic files.
4. Being worse than plain tools for English and other languages.

## Approaches considered

1. **Ports over an existing library (chosen).** One core on top of nass, plugged into one program after another. People benefit from the first port. The cost is depending on a young project.
2. **Our own library first.** Full control, but it repeats finished work and users feel nothing for a while.
3. **Patch each program upstream.** The best final result, but slow, and each project has to agree. Better later, with working ports as proof.

## How it works

One Rust workspace with three parts:

```
yusr/
  crates/core     matching rules, words and positions
  crates/cli      the yusr command
  crates/sqlite   the SQLite extension
  tests/words     shared pairs that must match, or must not
```

### Core

Built on `nass` 0.4.1 (MIT), pinned to that exact version. nass maps every normalized letter back to its place in the original, which is what makes correct highlighting possible. Only the core touches nass, so it can be replaced or forked without changing the ports.

Two modes:

1. **Forgiving (default).** nass level `loose`. Ignores diacritics and tatweel, and treats these as equal: أ إ آ ا, ة ه, ى ي, ؤ و, ئ ي, and Arabic and Western digits.
2. **Strict.** Ignores only diacritics, tatweel and invisible marks, and treats digits as equal. Letters must match, so "على" and "علي" stay different, and so do "أحمد" and "احمد". nass has no such level (its `search` level already merges "على" and "علي"), so the core builds it from nass `clean` plus its own removal of marks, and keeps the positions correct.

### The yusr command

```
yusr احمد notes/
notes/a.txt:3:  ذهب [أَحْمَد] إلى المكتبة
```

1. `yusr <words> [paths]`. Searches folders recursively, or standard input when it is piped.
2. Matches inside words by default, as `grep` does. `--word` matches whole words only.
3. `--strict`, `--count`, `--files`, `--json`, `--no-color`.
4. Skips binary files and anything listed in `.gitignore`. `--all` turns that off.
5. Reads UTF-8, and also Windows 1256 when a file is not valid UTF-8, since many old Arabic files use it.
6. Exit codes follow `grep`: 0 found, 1 not found, 2 error.
7. Messages follow the system language, Arabic or English.
8. Forgiving mode treats punctuation as a space, so `a.b` also finds "a b". A search made only of punctuation falls back to an exact search.

### The SQLite extension

```sql
.load ./yusr
CREATE VIRTUAL TABLE notes USING fts5(body, tokenize = 'yusr');
SELECT highlight(notes, 0, '[', ']') FROM notes WHERE notes MATCH 'احمد';
```

1. An FTS5 tokenizer called `yusr`, with `tokenize = 'yusr strict'` for strict mode.
2. A function `yusr_normalize(text)` for ordinary columns, comparisons and indexes.
3. Words are reported at their original positions, so `highlight()` and `snippet()` work on the original text.
4. An existing table must be created again with the new tokenizer. The guide explains how.

**Known limit:** full text search compares whole words, so `مكتبة` will not find "المكتبة". In SQLite, `ال` and the attached و ف ب ك ل need their own rule, because removing them blindly breaks words such as "والد". This is the first thing to add after this version. The `yusr` command does not have this limit, because it looks inside words.

## Testing

1. A shared list of word pairs, matching and not matching, run against the core, the command and the extension.
2. Position tests: every reported match, cut from the original text, must normalize to the searched words.
3. Random input tests, so broken text never causes a crash.
4. The SQLite failures listed above, repeated with the extension loaded.
5. A comparison with `grep` on English text.

## Decisions

1. The name Yusr. No package called `yusr` turned up on npm or crates.io in a quick check.
2. Rust, because one core can serve the terminal, SQLite, PostgreSQL and browsers.
3. The MIT license, unlike Atlal's AGPL, so any app can include it.
4. The README and guide are written in Arabic first, then English.
5. Forgiving is the default, because people rarely type hamza and diacritics when searching.

## Added later: attached letters in SQLite

Built on 2026-12-23, after the first version. It replaces the known limit in the SQLite section above.

1. A document word is stored as written, and also without its article (ال, وال, بال, كال, فال, لل and similar) or its attached letter (و ف ب ك ل). Both share one position, so phrases and `highlight()` still work.
2. A search word only loses its article. A search ending in `*` is used as typed.
3. After a bare ال or لل at least two letters must remain, after وال, بال and the like three, and after a single letter four.
4. A word that begins with a written hamza, such as "ألعاب", has no article.
5. Which words keep their first letter is decided by the lists in `crates/core/src/words`, made from word counts by `words/make.py`. See `words/SOURCES.md`.
6. Checked on 20,396 lines of the same pages with 18 searches: no earlier match was lost, "لغة" went from 46 lines to 127, "طاقة" does not match "بطاقة", and "له" does not match "الله". The full text table grew from 3.9 to 4.4 MB.
