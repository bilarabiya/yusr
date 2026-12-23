use yusr_core::{Mode, Query};

pub fn places(text: &str, words: &str, mode: Mode, whole_word: bool) -> Vec<u32> {
    let query = Query::new(words, mode, whole_word);
    let mut out = Vec::new();
    let mut before = 0;
    for line in text.split('\n') {
        let (mut byte, mut unit) = (0, before);
        for r in query.find(line) {
            for at in [r.start, r.end] {
                unit += line[byte..at].encode_utf16().count() as u32;
                byte = at;
                out.push(unit);
            }
        }
        before = unit + line[byte..].encode_utf16().count() as u32 + 1;
    }
    out
}

#[no_mangle]
pub extern "C" fn take(len: usize) -> *mut u8 {
    Box::leak(vec![0u8; len].into_boxed_slice()).as_mut_ptr()
}

unsafe fn given(at: *mut u8, len: usize) -> String {
    let bytes = Vec::from(Box::from_raw(std::ptr::slice_from_raw_parts_mut(at, len)));
    String::from_utf8(bytes).unwrap_or_default()
}

#[no_mangle]
pub unsafe extern "C" fn find(text: *mut u8, text_len: usize, words: *mut u8, words_len: usize, strict: u32, whole_word: u32) -> *mut u32 {
    let mode = if strict == 0 { Mode::Forgiving } else { Mode::Strict };
    let mut out = places(&given(text, text_len), &given(words, words_len), mode, whole_word != 0);
    out.insert(0, out.len() as u32);
    Box::leak(out.into_boxed_slice()).as_mut_ptr()
}

#[no_mangle]
pub unsafe extern "C" fn done(answer: *mut u32) {
    let len = *answer as usize + 1;
    drop(Box::from_raw(std::ptr::slice_from_raw_parts_mut(answer, len)));
}
