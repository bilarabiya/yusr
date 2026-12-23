use std::env;

pub struct Messages {
    pub help: &'static str,
    pub no_words: &'static str,
    pub bad_option: &'static str,
}

const ARABIC: Messages = Messages {
    help: "يُسر: بحث يجد الكلمة العربية كيفما كتبت

الاستعمال:
  yusr <الكلمات> [ملفات أو مجلدات]

يبحث في المجلد الحالي إن لم تذكر مكانا، أو في ما يصله من أمر آخر.
ضع الكلمات بين علامتي تنصيص إن كانت أكثر من كلمة.

الخيارات:
  -w, --word      الكلمة كاملة فقط، لا جزء من كلمة
  -s, --strict    طابق الحروف كما هي، وتجاهل التشكيل والتطويل فقط
  -c, --count     اعرض عدد السطور المطابقة في كل ملف
  -l, --files     اعرض أسماء الملفات فقط
  -n, --names     ابحث في أسماء الملفات لا في محتواها، بأي ترتيب للكلمات
  -a, --all       ابحث أيضا في الملفات المخفية وما يستثنيه .gitignore
      --json      اكتب كل نتيجة في سطر JSON
      --no-color  بلا ألوان
  -h, --help      هذه المساعدة
  -V, --version   رقم الإصدار
",
    no_words: "اكتب ما تبحث عنه، مثل: yusr احمد",
    bad_option: "خيار غير معروف",
};

const ENGLISH: Messages = Messages {
    help: "yusr: search that finds Arabic however it was written

Usage:
  yusr <words> [files or folders]

Searches the current folder when no place is given, or whatever is piped in.
Put the words in quotes when there is more than one.

Options:
  -w, --word      whole words only
  -s, --strict    letters must match, only diacritics and tatweel are ignored
  -c, --count     show how many lines match in each file
  -l, --files     show file names only
  -n, --names     search file names instead of what is inside, words in any order
  -a, --all       include hidden files and those listed in .gitignore
      --json      write each result as a line of JSON
      --no-color  no colours
  -h, --help      this help
  -V, --version   version number
",
    no_words: "say what to search for, for example: yusr احمد",
    bad_option: "unknown option",
};

pub fn messages() -> &'static Messages {
    let lang = ["LC_ALL", "LC_MESSAGES", "LANG"].iter().filter_map(|k| env::var(k).ok()).find(|v| !v.is_empty());
    match lang {
        Some(l) if l.starts_with("ar") => &ARABIC,
        _ => &ENGLISH,
    }
}
