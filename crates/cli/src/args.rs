use std::ffi::OsString;
use std::path::PathBuf;

use lexopt::prelude::*;

#[derive(Default)]
pub struct Args {
    pub words: String,
    pub paths: Vec<PathBuf>,
    pub word: bool,
    pub strict: bool,
    pub count: bool,
    pub files: bool,
    pub names: bool,
    pub json: bool,
    pub no_color: bool,
    pub all: bool,
}

pub enum Ask {
    Search(Args),
    Help,
    Version,
}

pub enum Wrong {
    NoWords,
    Option(String),
}

pub fn read(from: impl IntoIterator<Item = OsString>) -> Result<Ask, Wrong> {
    let mut args = Args::default();
    let mut words = None;
    let mut parser = lexopt::Parser::from_iter(from);
    while let Some(arg) = parser.next().map_err(|e| Wrong::Option(e.to_string()))? {
        match arg {
            Short('w') | Long("word") => args.word = true,
            Short('s') | Long("strict") => args.strict = true,
            Short('c') | Long("count") => args.count = true,
            Short('l') | Long("files") => args.files = true,
            Short('n') | Long("names") => args.names = true,
            Short('a') | Long("all") => args.all = true,
            Long("json") => args.json = true,
            Long("no-color") => args.no_color = true,
            Short('h') | Long("help") => return Ok(Ask::Help),
            Short('V') | Long("version") => return Ok(Ask::Version),
            Value(v) if words.is_none() => words = Some(v.to_string_lossy().into_owned()),
            Value(v) => args.paths.push(v.into()),
            Short(c) => return Err(Wrong::Option(format!("-{c}"))),
            Long(l) => return Err(Wrong::Option(format!("--{l}"))),
        }
    }
    args.words = words.filter(|w| args.names || !w.is_empty()).ok_or(Wrong::NoWords)?;
    Ok(Ask::Search(args))
}
