<div dir="rtl">

# يُسر

بحث يجد الكلمة العربية كيفما كتبت. ابحث عن `احمد` فيجد «أَحْمَد»، وعن `المكتبه` فيجد «المكتبة»، وعن `2004` فيجد «٢٠٠٤».

لا يغير يُسر نصوصك أبدا، بل يقرؤها ويعرضها كما كتبت.

المشروع في بدايته، وقد جرب على لينكس فقط.

## البحث في سطر الأوامر

</div>

```sh
cargo install --git https://github.com/bilarabiya/yusr yusr
yusr احمد notes/
```

```
notes/a.txt:3:ذهب أَحْمَد إلى المكتبة
```

<div dir="rtl">

يبحث في المجلد الحالي إن لم تذكر مكانا، ويقرأ ملفات UTF-8 و UTF-16 والملفات العربية القديمة بترميز Windows 1256.

1. `--word` الكلمة كاملة فقط.
2. `--strict` طابق الحروف كما هي، وتجاهل التشكيل والتطويل وشكل الأرقام فقط.
3. `--count` عدد السطور في كل ملف، و `--files` أسماء الملفات فقط.
4. `--names` ابحث في أسماء الملفات لا في محتواها: يجد `yusr --names "احمد تقرير"` الملف `تقرير أحمد.pdf`.
5. `--json` نتيجة في كل سطر، للبرامج الأخرى.
6. `--all` ابحث أيضا في الملفات المخفية وما يستثنيه `.gitignore`.

## البحث في SQLite

</div>

```sh
git clone https://github.com/bilarabiya/yusr
cd yusr
cargo build --release -p yusr-sqlite
sqlite3 notes.db
```

```sql
.load ./target/release/libyusr
CREATE VIRTUAL TABLE notes USING fts5(body, tokenize = 'yusr');
INSERT INTO notes VALUES ('ذهب أَحْمَد إلى المكتبة');
SELECT highlight(notes, 0, '[', ']') FROM notes WHERE notes MATCH 'احمد';
```

<div dir="rtl">

للمطابقة الدقيقة اكتب `tokenize = 'yusr strict'`. وللأعمدة العادية استعمل الدالة `yusr_normalize(text)` في المقارنة والفهارس.

الجدول الموجود لا يتغير محلله، فأنشئ جدولا جديدا وانقل إليه النص:

</div>

```sql
CREATE VIRTUAL TABLE notes_new USING fts5(body, tokenize = 'yusr');
INSERT INTO notes_new (rowid, body) SELECT rowid, body FROM notes;
```

<div dir="rtl">

يجد البحث عن `مكتبة` الكلمات «المكتبة» و«بالمكتبة» و«للمكتبة» أيضا، والعكس صحيح. ويجد `مجتمع` كلمة «ومجتمع». ولا تفصل الحروف التي هي من أصل الكلمة، فلا يجد `طاقة` كلمة «بطاقة»، ولا يجد `له` كلمة «الله». ومع `strict` لا يفصل شيء.

إن وجدت كلمة فصلت خطأ فأضفها إلى `tests/words/attached.tsv` وأرسلها.

حمل الإضافة في كل اتصال يستعمل الجدول، وإلا فلن يعرف SQLite المحلل.

## البحث في صفحات المتصفح

إضافة لكروم وفايرفوكس تفتح شريط بحث صغيرا في الصفحة، بزرها أو بالاختصار Alt+Shift+F. لا ترى الإضافة صفحة إلا حين تفتح الشريط فيها، ولا تحفظ شيئا ولا ترسل شيئا.

لم تنشر في متاجر الإضافات بعد. لبنائها تحتاج Node و pnpm وهدف `wasm32-unknown-unknown` للغة Rust:

</div>

```sh
cd extension
pnpm install
pnpm build
```

<div dir="rtl">

في كروم افتح `chrome://extensions` وفعل وضع المطور ثم حمل المجلد `extension/dist`. وفي فايرفوكس افتح `about:debugging#/runtime/this-firefox` واختر الملف `extension/dist/manifest.json`، ويبقى حتى تغلق المتصفح.

لا تبحث الإضافة في الإطارات داخل الصفحة ولا ملفات PDF ولا حقول الكتابة.

## البحث في Neovim

ابحث بـ `/` أو `?` كعادتك، فيجد `احمد` كلمة «أَحْمَد». وتعمل `n` و `N` والتلوين و `:%s//` كما هي، ولا يتغير البحث باللاتينية. لا تحتاج الإضافة إلى بناء شيء. مع lazy.nvim:

</div>

```lua
{ "bilarabiya/yusr", lazy = false }
```

<div dir="rtl">

`:Yusr strict` للمطابقة الدقيقة، و `:Yusr off` لإيقافها، و `:Yusr forgiving` للعودة.

تطفئ الإضافة الخيار `arabicshape`، لأن Neovim يخلط معه بين «سلام» و«سلم» في البحث. فإن كانت طرفيتك لا تصل الحروف العربية بنفسها فستظهر منفصلة.

لا تشمل الإضافة الأمر `:s/كلمة/` المكتوب مباشرة، فابحث أولا ثم استعمل `:%s//`.

ومع [Telescope](https://github.com/nvim-telescope/telescope.nvim) يبحث `:Telescope yusr` في ملفات المشروع كلها. يحتاج إلى الأمر `yusr` المذكور في أول الصفحة، وإلى Neovim 0.11 أو أحدث. ويفتح `:Telescope yusr files` الملفات بأسمائها، مثل `find_files` لكنه يجد `تقرير أحمد.pdf` إن كتبت `تقرير احمد`، ولا يحتاج إلى الأمر `yusr`. ولربطهما بمفتاحين:

</div>

```lua
vim.keymap.set("n", "<leader>/", "<cmd>Telescope yusr<cr>")
vim.keymap.set("n", "<C-p>", "<cmd>Telescope yusr files<cr>")
```

<div dir="rtl">

## ما يعده يُسر متساويا

1. الحروف مع التشكيل أو التطويل وبدونهما.
2. أ إ آ ا، و ة ه، و ى ي، و ؤ و، و ئ ي، وتهمل الهمزة المفردة ء.
3. الأرقام ٠١٢ و 012.
4. الحروف اللاتينية الكبيرة والصغيرة، و é مع e.
5. علامات الترقيم والمسافات.

لهذا قد يجمع البحث كلمتين مختلفتين مثل «على» و«علي». استعمل `--strict` حين يهمك الفرق.

## حدود معروفة

1. في SQLite لا تفصل الحروف المفردة و ف ب ك ل إلا إذا بقي بعدها أربعة أحرف أو أكثر، فلا يجد `مصر` كلمة «بمصر». أما الأمر `yusr` فيبحث داخل الكلمات.
2. لا يبحث بالجذر أو الجمع، فلا يجد `كتاب` كلمة «كتب».

</div>

# Yusr

Search that finds Arabic however it was written: `احمد` finds "أَحْمَد", `المكتبه` finds "المكتبة", and `2004` finds "٢٠٠٤". Yusr never changes your text. It is new, and tested only on Linux.

**Terminal:** `cargo install --git https://github.com/bilarabiya/yusr yusr`, then `yusr احمد notes/`. `yusr --names احمد` searches file names instead. See `yusr --help` for the options.

**SQLite:** `cargo build --release -p yusr-sqlite`, load `target/release/libyusr`, and create FTS5 tables with `tokenize = 'yusr'`, or `'yusr strict'` to keep letters apart. `yusr_normalize(text)` works on ordinary columns. Load the extension in every connection that uses such a table. An existing table must be created again to use the new tokenizer.

In SQLite, `مكتبة` also finds "المكتبة", "بالمكتبة" and "للمكتبة", and the other way round. Letters that belong to the word stay: `طاقة` does not find "بطاقة". Strict mode separates nothing.

**Browser:** an extension for Chrome and Firefox adds a small find bar, opened with its button or Alt+Shift+F. It sees a page only when opened there, keeps nothing and sends nothing. It is not in the stores yet: run `pnpm install && pnpm build` in `extension` (this needs the `wasm32-unknown-unknown` Rust target), then load `extension/dist` as an unpacked or temporary extension. It does not search frames, PDF files or text fields.

**Neovim:** `{ "bilarabiya/yusr", lazy = false }` with lazy.nvim, nothing to build. Search with `/` or `?` as usual: `n`, `N`, highlighting and `:%s//` keep working, and Latin searches are untouched. `:Yusr strict` keeps letters apart, `:Yusr off` stops it. The plugin turns `arabicshape` off, because with it on Neovim confuses "سلام" with "سلم" when searching. If your terminal does not join Arabic letters itself, they will look separate. A word typed directly in `:s/word/` is not covered: search first, then use `:%s//`. With Telescope, `:Telescope yusr` searches the whole project. It needs the `yusr` command above and Neovim 0.11 or newer. `:Telescope yusr files` is `find_files` with the same rules for names, and does not need the command.

**Limits:** in SQLite the single letters و ف ب ك ل are only separated when at least four letters remain, so `مصر` does not find "بمصر" there. There is no matching by root or plural.

Built on [nass](https://github.com/samt-qa/nass) for Arabic normalization. MIT license.
