use std::ffi::{c_char, c_int, c_uchar, c_void, CStr};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::ptr;

use libsqlite3_sys as ffi;
use yusr_core::{attached, fold, words, Drop, Mode};

const QUERY: c_int = 0x1;
const PREFIX: c_int = 0x2;
const SAME_PLACE: c_int = 0x1;

type TokenFn = unsafe extern "C" fn(*mut c_void, c_int, *const c_char, c_int, c_int, c_int) -> c_int;

#[repr(C)]
struct Tokenizer {
    create: unsafe extern "C" fn(*mut c_void, *mut *const c_char, c_int, *mut *mut Mode) -> c_int,
    delete: unsafe extern "C" fn(*mut Mode),
    tokenize: unsafe extern "C" fn(*mut Mode, *mut c_void, c_int, *const c_char, c_int, Option<TokenFn>) -> c_int,
}

#[repr(C)]
struct Fts5 {
    version: c_int,
    create_tokenizer:
        unsafe extern "C" fn(*mut Fts5, *const c_char, *mut c_void, *mut Tokenizer, Option<unsafe extern "C" fn(*mut c_void)>) -> c_int,
}

fn guard(work: impl FnOnce() -> c_int) -> c_int {
    catch_unwind(AssertUnwindSafe(work)).unwrap_or(ffi::SQLITE_ERROR)
}

unsafe fn text_of(at: *const c_char, len: c_int) -> Vec<u8> {
    match usize::try_from(len) {
        Ok(n) if n > 0 && !at.is_null() => std::slice::from_raw_parts(at.cast::<u8>(), n).to_vec(),
        _ => Vec::new(),
    }
}

unsafe extern "C" fn create(_: *mut c_void, args: *mut *const c_char, n: c_int, out: *mut *mut Mode) -> c_int {
    guard(|| {
        let mode = match n {
            0 => Mode::Forgiving,
            1 if CStr::from_ptr(*args).to_bytes().eq_ignore_ascii_case(b"strict") => Mode::Strict,
            _ => return ffi::SQLITE_ERROR,
        };
        *out = Box::into_raw(Box::new(mode));
        ffi::SQLITE_OK
    })
}

unsafe extern "C" fn delete(mode: *mut Mode) {
    if !mode.is_null() {
        drop(Box::from_raw(mode));
    }
}

fn valid(bytes: Vec<u8>) -> String {
    String::from_utf8(bytes).unwrap_or_else(|e| {
        let mut out = String::with_capacity(e.as_bytes().len());
        for chunk in e.as_bytes().utf8_chunks() {
            out.push_str(chunk.valid());
            out.extend(chunk.invalid().iter().map(|_| '\0'));
        }
        out
    })
}

unsafe extern "C" fn tokenize(
    mode: *mut Mode,
    ctx: *mut c_void,
    flags: c_int,
    at: *const c_char,
    len: c_int,
    token: Option<TokenFn>,
) -> c_int {
    guard(|| {
        let Some(token) = token else { return ffi::SQLITE_ERROR };
        let text = valid(text_of(at, len));
        let drop = match flags {
            _ if *mode == Mode::Strict || flags & PREFIX != 0 => None,
            _ if flags & QUERY != 0 => Some(Drop::Article),
            _ => Some(Drop::All),
        };
        let mut answer = ffi::SQLITE_OK;
        words(&text, *mode, |word, place| {
            let mut send = |w: &str, same: c_int| {
                answer = token(ctx, same, w.as_ptr().cast(), w.len() as c_int, place.start as c_int, place.end as c_int);
                answer == ffi::SQLITE_OK
            };
            let rest = drop.map_or(Vec::new(), |d| attached(word, &text[place.clone()], d));
            send(word, 0) && rest.into_iter().all(|w| send(w, SAME_PLACE))
        });
        answer
    })
}

unsafe extern "C" fn normalize(ctx: *mut ffi::sqlite3_context, n: c_int, args: *mut *mut ffi::sqlite3_value) {
    let answer = guard(|| {
        let read = |i: usize| {
            let v = *args.add(i);
            let at: *const c_uchar = ffi::sqlite3_value_text(v);
            (!at.is_null()).then(|| valid(text_of(at.cast(), ffi::sqlite3_value_bytes(v))))
        };
        let Some(text) = read(0) else { return ffi::SQLITE_OK };
        let mode = match (n > 1).then(|| read(1)) {
            None => Mode::Forgiving,
            Some(Some(m)) if m.eq_ignore_ascii_case("strict") => Mode::Strict,
            Some(_) => {
                let say = c"yusr_normalize: the second value can only be 'strict'";
                ffi::sqlite3_result_error(ctx, say.as_ptr(), -1);
                return ffi::SQLITE_OK;
            }
        };
        let out = fold(&text, mode);
        ffi::sqlite3_result_text(ctx, out.as_ptr().cast(), out.len() as c_int, ffi::SQLITE_TRANSIENT());
        ffi::SQLITE_OK
    });
    if answer != ffi::SQLITE_OK {
        ffi::sqlite3_result_error_code(ctx, answer);
    }
}

unsafe fn fts5(db: *mut ffi::sqlite3) -> *mut Fts5 {
    let mut api: *mut Fts5 = ptr::null_mut();
    let mut stmt = ptr::null_mut();
    if ffi::sqlite3_prepare_v2(db, c"SELECT fts5(?1)".as_ptr(), -1, &mut stmt, ptr::null_mut()) == ffi::SQLITE_OK {
        ffi::sqlite3_bind_pointer(stmt, 1, (&raw mut api).cast(), c"fts5_api_ptr".as_ptr(), None);
        ffi::sqlite3_step(stmt);
    }
    ffi::sqlite3_finalize(stmt);
    api
}

unsafe fn register(db: *mut ffi::sqlite3) -> c_int {
    let flags = ffi::SQLITE_UTF8 | ffi::SQLITE_DETERMINISTIC | ffi::SQLITE_INNOCUOUS;
    for n in [1, 2] {
        let done =
            ffi::sqlite3_create_function_v2(db, c"yusr_normalize".as_ptr(), n, flags, ptr::null_mut(), Some(normalize), None, None, None);
        if done != ffi::SQLITE_OK {
            return done;
        }
    }
    let api = fts5(db);
    if api.is_null() || (*api).version < 2 {
        return ffi::SQLITE_OK;
    }
    let mut tokenizer = Tokenizer { create, delete, tokenize };
    ((*api).create_tokenizer)(api, c"yusr".as_ptr(), ptr::null_mut(), &mut tokenizer, None)
}

#[no_mangle]
pub unsafe extern "C" fn sqlite3_yusr_init(db: *mut ffi::sqlite3, _: *mut *mut c_char, api: *mut ffi::sqlite3_api_routines) -> c_int {
    guard(|| match ffi::rusqlite_extension_init2(api) {
        Ok(()) => register(db),
        Err(_) => ffi::SQLITE_ERROR,
    })
}
