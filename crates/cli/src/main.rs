mod args;
mod messages;
mod read;

use std::env;
use std::fs;
use std::io::{self, BufWriter, IsTerminal, Read, Write};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{sync_channel, Receiver, SyncSender};
use std::sync::Mutex;
use std::thread;

use args::{Args, Ask, Wrong};
use ignore::WalkBuilder;
use regex::Regex;
use yusr_core::{Mode, Query};

const WAITING: usize = 256;
const MOST: usize = 12;

struct Search<W: Write> {
    look: Look,
    parts: Vec<Query>,
    count: usize,
    found: bool,
    failed: bool,
    out: W,
}

struct Look {
    args: Args,
    query: Query,
    filter: Option<Regex>,
    color: bool,
    named: bool,
}

enum Step {
    Found(Receiver<io::Result<(Vec<u8>, bool)>>, String),
    Failed(String),
}

fn complain(place: &str, problem: &dyn std::fmt::Display) {
    eprintln!("yusr: {place}: {problem}");
}

impl Look {
    fn text(&self, name: &str, text: &str, out: &mut impl Write) -> io::Result<bool> {
        let bytes = text.as_bytes();
        let (mut count, mut number, mut counted, mut at) = (0usize, 1usize, 0usize, 0usize);
        while at < text.len() {
            let near = match &self.filter {
                Some(filter) => match filter.find_at(text, at) {
                    Some(m) => m.start(),
                    None => break,
                },
                None => at,
            };
            let start = memchr::memrchr(b'\n', &bytes[at..near]).map_or(at, |i| at + i + 1);
            let end = memchr::memchr(b'\n', &bytes[near..]).map_or(text.len(), |i| near + i);
            let line = &text[start..end];
            let line = if end < text.len() { line.strip_suffix('\r').unwrap_or(line) } else { line };
            at = end + 1;
            let places = self.query.find(line);
            if places.is_empty() {
                continue;
            }
            count += 1;
            if self.args.files {
                break;
            }
            if !self.args.count {
                number += memchr::memchr_iter(b'\n', &bytes[counted..start]).count();
                counted = start;
                self.line(name, number, line, &places, out)?;
            }
        }
        if count == 0 {
            return Ok(false);
        }
        if self.args.files {
            writeln!(out, "{name}")?;
        } else if self.args.count && self.named {
            writeln!(out, "{name}:{count}")?;
        } else if self.args.count {
            writeln!(out, "{count}")?;
        }
        Ok(true)
    }

    fn line(&self, name: &str, number: usize, line: &str, places: &[Range<usize>], out: &mut impl Write) -> io::Result<()> {
        if self.args.json {
            let matches: Vec<_> =
                places.iter().map(|r| serde_json::json!({ "start": r.start, "end": r.end, "text": &line[r.clone()] })).collect();
            let row = serde_json::json!({ "path": name, "line": number, "text": line, "matches": matches });
            return writeln!(out, "{row}");
        }
        if self.named {
            write!(out, "{name}:{number}:")?;
        }
        self.painted(line, places, out)
    }

    fn painted(&self, line: &str, places: &[Range<usize>], out: &mut impl Write) -> io::Result<()> {
        if !self.color {
            return writeln!(out, "{line}");
        }
        let mut at = 0;
        for r in places {
            write!(out, "{}\x1b[1;31m{}\x1b[0m", &line[at..r.start], &line[r.clone()])?;
            at = r.end;
        }
        writeln!(out, "{}", &line[at..])
    }

    fn file(&self, path: &Path) -> io::Result<(Vec<u8>, bool)> {
        let mut out = Vec::new();
        let found = match read::file(path)? {
            Some(text) => self.text(&path.display().to_string(), &text, &mut out)?,
            None => false,
        };
        Ok((out, found))
    }
}

fn short(path: &Path) -> &Path {
    path.strip_prefix("./").unwrap_or(path)
}

impl<W: Write> Search<W> {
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
        if self.look.args.count {
            Ok(())
        } else if self.look.args.json {
            let matches: Vec<_> =
                places.iter().map(|r| serde_json::json!({ "start": r.start, "end": r.end, "text": &shown[r.clone()] })).collect();
            let row = serde_json::json!({ "path": shown, "matches": matches });
            writeln!(self.out, "{row}")
        } else {
            self.look.painted(shown, &places, &mut self.out)
        }
    }

    fn wrong(&mut self, place: &str, problem: &dyn std::fmt::Display) {
        complain(place, problem);
        self.failed = true;
    }

    fn text(&mut self, name: &str, text: io::Result<Option<String>>) -> io::Result<()> {
        match text {
            Ok(Some(text)) => self.found |= self.look.text(name, &text, &mut self.out)?,
            Ok(None) => {}
            Err(e) => self.wrong(name, &e),
        }
        Ok(())
    }

    fn stdin(&mut self) -> io::Result<()> {
        let mut bytes = Vec::new();
        let read = io::stdin().lock().read_to_end(&mut bytes);
        self.text("-", read.map(|_| read::decode(bytes)))
    }

    fn walk(&self, path: &Path) -> ignore::Walk {
        let mut walk = WalkBuilder::new(path);
        walk.standard_filters(!self.look.args.all).require_git(false).sort_by_file_name(|a, b| a.cmp(b));
        walk.build()
    }

    fn names(&mut self, path: &Path) -> io::Result<()> {
        for entry in self.walk(path) {
            match entry {
                Ok(e) if e.file_type().is_some_and(|t| t.is_file()) => {
                    let p = e.path();
                    let shown = short(p).display().to_string();
                    let inside = p.strip_prefix(path).unwrap_or(p).display().to_string();
                    self.name(&shown, shown.len().saturating_sub(inside.len()))?;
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

    fn folder(&mut self, path: &Path) -> io::Result<()> {
        let walk = self.walk(path);
        let Search { look, out, found, failed, .. } = self;
        let look = &*look;
        let (order, steps) = sync_channel::<Step>(WAITING);
        let (give, take) = sync_channel::<(PathBuf, SyncSender<_>)>(WAITING);
        let take = Mutex::new(take);
        let stop = AtomicBool::new(false);
        thread::scope(|scope| {
            for _ in 0..thread::available_parallelism().map_or(1, |n| n.get().min(MOST)) {
                let (take, stop) = (&take, &stop);
                scope.spawn(move || loop {
                    let job = take.lock().map(|t| t.recv());
                    let Ok(Ok((path, answer))) = job else { return };
                    if stop.load(Ordering::Relaxed) {
                        return;
                    }
                    let _ = answer.send(look.file(&path));
                });
            }
            scope.spawn(move || {
                for entry in walk {
                    let step = match entry {
                        Ok(e) if e.file_type().is_some_and(|t| t.is_file()) => {
                            let path = short(e.path()).to_path_buf();
                            let (answer, wait) = sync_channel(1);
                            let name = path.display().to_string();
                            if give.send((path, answer)).is_err() {
                                return;
                            }
                            Step::Found(wait, name)
                        }
                        Ok(_) => continue,
                        Err(e) => Step::Failed(e.to_string()),
                    };
                    if order.send(step).is_err() {
                        return;
                    }
                }
            });
            for step in steps {
                match step {
                    Step::Found(wait, name) => match wait.recv() {
                        Ok(Ok((bytes, any))) => {
                            *found |= any;
                            if let Err(e) = out.write_all(&bytes) {
                                stop.store(true, Ordering::Relaxed);
                                return Err(e);
                            }
                        }
                        Ok(Err(e)) => {
                            complain(&name, &e);
                            *failed = true;
                        }
                        Err(_) => *failed = true,
                    },
                    Step::Failed(problem) => {
                        eprintln!("yusr: {problem}");
                        *failed = true;
                    }
                }
            }
            Ok(())
        })
    }

    fn all(&mut self, paths: &[PathBuf]) -> io::Result<()> {
        for path in paths {
            if self.look.args.names && !path.is_dir() {
                if let Err(e) = fs::metadata(path) {
                    self.wrong(&path.display().to_string(), &e);
                    continue;
                }
                let shown = path.display().to_string();
                let last = path.file_name().map_or(0, |n| n.to_string_lossy().len());
                self.name(&shown, shown.len() - last)?;
            } else if path.as_os_str() == "-" {
                self.stdin()?;
            } else if !path.is_dir() {
                self.text(&path.display().to_string(), read::file(path))?;
            } else if self.look.args.names {
                self.names(path)?;
            } else {
                self.folder(path)?;
            }
        }
        if self.look.args.names && self.look.args.count {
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
    let query = Query::new(&args.words, mode, args.word);
    let mut search = Search {
        parts: args.words.split_whitespace().map(|w| Query::new(w, mode, args.word)).collect(),
        count: 0,
        found: false,
        failed: false,
        out: BufWriter::new(stdout.lock()),
        look: Look {
            filter: query.pattern().and_then(|p| Regex::new(&p).ok()),
            query,
            color: stdout.is_terminal() && !args.no_color && env::var_os("NO_COLOR").is_none_or(|v| v.is_empty()),
            named: paths.len() > 1 || paths[0].is_dir(),
            args,
        },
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
