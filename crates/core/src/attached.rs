use crate::{fold, Mode};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Drop {
    Article,
    All,
}

const NOT_AFTER_ARTICLE: [&str; 6] = ["له", "ذي", "تي", "لي", "ان", "ذين"];

const OWN_LETTER: [&str; 60] = [
    "وسايل",
    "وحدها",
    "وحدهم",
    "واحدا",
    "وصفات",
    "وصلات",
    "وزاره",
    "وجهات",
    "وكاله",
    "وفاتها",
    "فقرات",
    "فواصل",
    "فعاليه",
    "فعاليات",
    "فضايح",
    "فصيحه",
    "فطاير",
    "بطاقه",
    "بطاقات",
    "بطاقتك",
    "بلديه",
    "بلديات",
    "بريدي",
    "بريدك",
    "برهان",
    "بابها",
    "بعضها",
    "بعضهم",
    "بدايه",
    "بحيره",
    "بنايه",
    "بعيدا",
    "بعيده",
    "بشاره",
    "بساطه",
    "لينكس",
    "لماذا",
    "لدينا",
    "لديها",
    "لديهم",
    "لطيفه",
    "ليالي",
    "لسانه",
    "لبنان",
    "لبناني",
    "كاملا",
    "كامله",
    "كتابه",
    "كتابات",
    "كلامه",
    "كلامها",
    "كميات",
    "كفاره",
    "كراسي",
    "كبيره",
    "كبيرا",
    "كثيره",
    "كثيرون",
    "كيفيه",
    "كواليس",
];

const SHORTEST_AFTER_LETTER: usize = 4;

const SHORT_WORDS: [&str; 116] = [
    "مصر", "قطر", "غزه", "دبي", "لغه", "عام", "عمل", "اسم", "شرح", "نشر", "عرض", "فتح", "طرق", "قسم", "دور", "صحه", "قوه", "وسط", "دول",
    "سنه", "يوم", "شهر", "نصف", "راس", "ملف", "حزب", "صوت", "نظم", "مقر", "سجن", "طرح", "دفع", "علم", "امن", "حكم", "طلب", "حرب", "ادب",
    "سعر", "امر", "مدن", "نسخ", "شعب", "رسم", "حفظ", "بيت", "وجه", "فصل", "حذف", "فضل", "شيخ", "رفض", "دين", "ضعف", "جيش", "عرب", "قصه",
    "عضو", "سفر", "نوع", "سوق", "شخص", "حدث", "حفل", "حجم", "طول", "حلم", "قصر", "فرق", "شكر", "روح", "ورق", "فرح", "طفل", "بنك", "نقل",
    "ربط", "دعم", "جمع", "هدف", "منع", "عدد", "رفع", "فوز", "لقب", "كسر", "كاس", "قتل", "خير", "خلق", "كتب", "صور", "خبر", "نقد", "شعر",
    "بحث", "درس", "قلب", "موت", "بحر", "نهر", "جبل", "ارض", "بلد", "ملك", "عهد", "عصر", "وقت", "زمن", "وطن", "حزن", "نور", "نار", "لعب",
    "جزء", "شكل",
];

fn after_article<'a>(word: &'a str, letters: &[char]) -> Vec<&'a str> {
    let joined = word
        .strip_prefix(['و', 'ف'])
        .filter(|r| r.starts_with("ال") || r.starts_with("لل") || r.strip_prefix(['ب', 'ك']).is_some_and(|x| x.starts_with("ال")));
    let rest = joined.unwrap_or(word);
    let inner = rest.strip_prefix(['ب', 'ك']).filter(|r| r.starts_with("ال")).unwrap_or(rest);
    let (bare, doubled) = match (inner.strip_prefix("ال"), inner.strip_prefix("لل")) {
        (Some(r), _) => {
            let alef = word[..word.len() - inner.len()].chars().count();
            if !matches!(letters.get(alef), Some('ا' | 'ٱ')) {
                return Vec::new();
            }
            (r, None)
        }
        (_, Some(r)) => (r, Some(&inner['ل'.len_utf8()..])),
        _ => return Vec::new(),
    };
    let plain = inner.len() == word.len();
    let shortest = if plain { 2 } else { 3 };
    if bare.chars().count() < shortest || NOT_AFTER_ARTICLE.contains(&bare) {
        return Vec::new();
    }
    std::iter::once(bare).chain(doubled).collect()
}

fn after_letter<'a>(word: &'a str, letters: &[char]) -> Option<&'a str> {
    if OWN_LETTER.contains(&word) || !word.starts_with(letters) {
        return None;
    }
    word.strip_prefix(letters).filter(|r| r.chars().count() >= SHORTEST_AFTER_LETTER || SHORT_WORDS.contains(r))
}

pub fn attached<'a>(word: &'a str, source: &str, drop: Drop) -> Vec<&'a str> {
    if !word.starts_with(['ا', 'و', 'ف', 'ب', 'ك', 'ل']) {
        return Vec::new();
    }
    let letters: Vec<char> = fold(source, Mode::Strict).chars().take(3).collect();
    let mut out = after_article(word, &letters);
    if drop == Drop::Article || !out.is_empty() {
        return out;
    }
    if let Some(rest) = after_letter(word, &['و', 'ف', 'ب', 'ك', 'ل']) {
        out.push(rest);
        if word.starts_with(['و', 'ف']) {
            out.extend(after_letter(rest, &['ب', 'ك', 'ل']));
        }
    }
    out
}
