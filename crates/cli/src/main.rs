mod args;
mod messages;
mod read;

use std::env;
use std::fs;
use std::io::{self, BufWriter, IsTerminal, Read, Write};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use args::{Args, Ask, Wrong};
use ignore::WalkBuilder;
use yusr_core::{Mode, Query};

struct Search<W: Write> {
    args: Args,
    query: Query,
    parts: Vec<Query>,
    count: usize,
    color: bool,
    named: bool,
    found: bool,
    failed: bool,
    out: W,
}

fn complain(place: &str, problem: &dyn std::fmt::Display) {
    eprintln!("yusr: {place}: {problem}");
}

impl<W: Write> Search<W> {
    fn bytes(&mut self, name: &str, bytes: Vec<u8>) -> io::Result<()> {
        let Some(text) = read::decode(bytes) else { return Ok(()) };
        let mut count = 0;
        for (i, line) in text.lines().enumerate() {
            let places = self.query.find(line);
            if places.is_empty() {
                continue;
            }
            count += 1;
            if self.args.files {
                break;
            }
            if !self.args.count {
                self.line(name, i + 1, line, &places)?;
            }
        }
        if count == 0 {
            return Ok(());
        }
        self.found = true;
        if self.args.files {
            writeln!(self.out, "{name}")
        } else if self.args.count && self.named {
            writeln!(self.out, "{name}:{count}")
        } else if self.args.count {
            writeln!(self.out, "{count}")
        } else {
            Ok(())
        }
    }

    fn line(&mut self, name: &str, number: usize, line: &str, places: &[Range<usize>]) -> io::Result<()> {
        if self.args.json {
            let matches: Vec<_> =
                places.iter().map(|r| serde_json::json!({ "start": r.start, "end": r.end, "text": &line[r.clone()] })).collect();
            let row = serde_json::json!({ "path": name, "line": number, "text": line, "matches": matches });
            return writeln!(self.out, "{row}");
        }
        if self.named {
            write!(self.out, "{name}:{number}:")?;
        }
        self.painted(line, places)
    }

    fn painted(&mut self, line: &str, places: &[Range<usize>]) -> io::Result<()> {
        if !self.color {
            return writeln!(self.out, "{line}");
        }
        let mut at = 0;
        for r in places {
            write!(self.out, "{}\x1b[1;31m{}\x1b[0m", &line[at..r.start], &line[r.clone()])?;
            at = r.end;
        }
        writeln!(self.out, "{}", &line[at..])
    }

    fn name(&mut self, shown: &str, from: usize) -> io::Result<()> {
        let mut places: Vec<Range<usize>> = Vec::new();
        for part in &self.parts {
            let found = part.find(&shown[from..]);
            if found.is_empty() {
                return Ok(());
            }
            places.extend(found.into_iter().map(|r| r.start + from..r.end + from));
        }
        places.sort_by_key(|r| (r.start, r.end));
        places.dedup_by(|b, a| {
            let touching = b.start < a.end;
            if touching {
                a.end = a.end.max(b.end);
            }
            touching
        });
        self.found = true;
        self.count += 1;
        if self.args.count {
            Ok(())
        } else if self.args.json {
            let matches: Vec<_> =
                places.iter().map(|r| serde_json::json!({ "start": r.start, "end": r.end, "text": &shown[r.clone()] })).collect();
            let row = serde_json::json!({ "path": shown, "matches": matches });
            writeln!(self.out, "{row}")
        } else {
            self.painted(shown, &places)
        }
    }

    fn stdin(&mut self) -> io::Result<()> {
        let mut bytes = Vec::new();
        if let Err(e) = io::stdin().lock().read_to_end(&mut bytes) {
            complain("-", &e);
            self.failed = true;
            return Ok(());
        }
        self.bytes("-", bytes)
    }

    fn file(&mut self, path: &Path) -> io::Result<()> {
        match fs::read(path) {
            Ok(bytes) => self.bytes(&path.display().to_string(), bytes),
            Err(e) => {
                complain(&path.display().to_string(), &e);
                self.failed = true;
                Ok(())
            }
        }
    }

    fn folder(&mut self, path: &Path) -> io::Result<()> {
        let mut walk = WalkBuilder::new(path);
        walk.standard_filters(!self.args.all).require_git(false).sort_by_file_name(|a, b| a.cmp(b));
        for entry in walk.build() {
            match entry {
                Ok(e) if e.file_type().is_some_and(|t| t.is_file()) => {
                    let p = e.path();
                    let short = p.strip_prefix("./").unwrap_or(p);
                    if self.args.names {
                        let shown = short.display().to_string();
                        let inside = p.strip_prefix(path).unwrap_or(p).display().to_string();
                        self.name(&shown, shown.len().saturating_sub(inside.len()))?;
                    } else {
                        self.file(short)?;
                    }
                }
                Ok(_) => {}
                Err(e) => {
                    eprintln!("yusr: {e}");
                    self.failed = true;
                }
            }
        }
        Ok(())
    }

    fn all(&mut self, paths: &[PathBuf]) -> io::Result<()> {
        for path in paths {
            if self.args.names && !path.is_dir() {
                if let Err(e) = fs::metadata(path) {
                    complain(&path.display().to_string(), &e);
                    self.failed = true;
                    continue;
                }
                let shown = path.display().to_string();
                let last = path.file_name().map_or(0, |n| n.to_string_lossy().len());
                self.name(&shown, shown.len() - last)?;
            } else if path.as_os_str() == "-" {
                self.stdin()?;
            } else if path.is_dir() {
                self.folder(path)?;
            } else {
                self.file(path)?;
            }
        }
        if self.args.names && self.args.count {
            writeln!(self.out, "{}", self.count)?;
        }
        self.out.flush()
    }
}

#[cfg(unix)]
fn piped() -> bool {
    use std::os::fd::AsFd;
    use std::os::unix::fs::FileTypeExt;
    let Ok(fd) = io::stdin().as_fd().try_clone_to_owned() else { return false };
    let Ok(kind) = fs::File::from(fd).metadata().map(|m| m.file_type()) else { return false };
    kind.is_file() || kind.is_fifo() || kind.is_socket()
}

#[cfg(not(unix))]
fn piped() -> bool {
    !io::stdin().is_terminal()
}

fn main() -> ExitCode {
    let say = messages::messages();
    let args = match args::read(env::args_os()) {
        Ok(Ask::Search(args)) => args,
        Ok(Ask::Help) => {
            let _ = io::stdout().write_all(say.help.as_bytes());
            return ExitCode::SUCCESS;
        }
        Ok(Ask::Version) => {
            let _ = writeln!(io::stdout(), "yusr {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        Err(Wrong::NoWords) => {
            eprintln!("yusr: {}", say.no_words);
            return ExitCode::from(2);
        }
        Err(Wrong::Option(o)) => {
            eprintln!("yusr: {}: {o}", say.bad_option);
            return ExitCode::from(2);
        }
    };
    let mut paths = args.paths.clone();
    if paths.is_empty() {
        paths.push(if !args.names && piped() { "-" } else { "." }.into());
    }
    let mode = if args.strict { Mode::Strict } else { Mode::Forgiving };
    let stdout = io::stdout();
    let mut search = Search {
        query: Query::new(&args.words, mode, args.word),
        parts: args.words.split_whitespace().map(|w| Query::new(w, mode, args.word)).collect(),
        count: 0,
        color: stdout.is_terminal() && !args.no_color && env::var_os("NO_COLOR").is_none_or(|v| v.is_empty()),
        named: paths.len() > 1 || paths[0].is_dir(),
        found: false,
        failed: false,
        out: BufWriter::new(stdout.lock()),
        args,
    };
    if let Err(e) = search.all(&paths) {
        if e.kind() != io::ErrorKind::BrokenPipe {
            complain("stdout", &e);
            return ExitCode::from(2);
        }
        std::process::exit(if search.failed { 2 } else { 0 });
    }
    match (search.failed, search.found) {
        (true, _) => ExitCode::from(2),
        (_, true) => ExitCode::SUCCESS,
        _ => ExitCode::from(1),
    }
}
