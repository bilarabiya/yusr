use encoding_rs::{Encoding, UTF_8, WINDOWS_1256};

const LOOK: usize = 8192;

pub fn decode(bytes: Vec<u8>) -> Option<String> {
    if let Some((encoding, _)) = Encoding::for_bom(&bytes).filter(|(e, _)| *e != UTF_8) {
        return Some(encoding.decode(&bytes).0.into_owned());
    }
    if bytes[..bytes.len().min(LOOK)].contains(&0) {
        return None;
    }
    match String::from_utf8(bytes) {
        Ok(text) => Some(text),
        Err(e) if mostly_utf8(e.as_bytes()) => Some(String::from_utf8_lossy(e.as_bytes()).into_owned()),
        Err(e) => Some(WINDOWS_1256.decode_without_bom_handling(e.as_bytes()).0.into_owned()),
    }
}

fn mostly_utf8(bytes: &[u8]) -> bool {
    let (mut good, mut bad) = (0usize, 0usize);
    for chunk in bytes.utf8_chunks() {
        good += chunk.valid().chars().filter(|c| !c.is_ascii()).count();
        bad += usize::from(!chunk.invalid().is_empty());
    }
    good > bad
}
