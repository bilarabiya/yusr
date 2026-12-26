<div align="center" dir="rtl">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/header-dark.png">
  <img alt="يُسر" width="420" src="images/header-light.png">
</picture>

### بحث يجد الكلمة العربية كيفما كُتبت

<p align="center" dir="rtl">
<a href="https://github.com/bilarabiya/yusr/releases/latest"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/bilarabiya/.github/main/badges/yusr/version-dark.svg"><img alt="الإصدار" src="https://raw.githubusercontent.com/bilarabiya/.github/main/badges/yusr/version-light.svg"></picture></a>
<a href="https://github.com/bilarabiya/yusr/actions/workflows/test.yml"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/bilarabiya/.github/main/badges/yusr/tests-dark.svg"><img alt="الاختبارات" src="https://raw.githubusercontent.com/bilarabiya/.github/main/badges/yusr/tests-light.svg"></picture></a>
<a href="https://github.com/bilarabiya/yusr/blob/master/LICENSE"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/bilarabiya/.github/main/badges/yusr/license-dark.svg"><img alt="الرخصة" src="https://raw.githubusercontent.com/bilarabiya/.github/main/badges/yusr/license-light.svg"></picture></a>
<a href="https://aur.archlinux.org/packages/yusr-git"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/bilarabiya/.github/main/badges/yusr/aur-dark.svg"><img alt="AUR" src="https://raw.githubusercontent.com/bilarabiya/.github/main/badges/yusr/aur-light.svg"></picture></a>
<a href="https://bilarabiya.github.io/projects/yusr/"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/bilarabiya/.github/main/badges/yusr/page-dark.svg"><img alt="الشرح في الموقع" src="https://raw.githubusercontent.com/bilarabiya/.github/main/badges/yusr/page-light.svg"></picture></a>
</p>

[الطرفية](#في-الطرفية) · [SQLite](#في-sqlite) · [المتصفح](#في-المتصفح) · [Neovim](#في-neovim)

</div>

<div dir="rtl">

اكتب `احمد` فتجد «أَحْمَد»، و `المكتبه` فتجد «المكتبة»، و `2004` فتجد «٢٠٠٤». لا يغير يُسر نصوصك أبدا، بل يقرؤها ويعرضها كما كُتبت.

</div>

<p align="center"><img alt="البحث عن احمد يجد أحمد بكل صور كتابتها" src="images/demo.gif"></p>

<div dir="rtl">

## في الطرفية

أسهل طريق على لينكس هو [ضبط](https://github.com/bilarabiya/dabt). يضيف الأمر `yusr` جاهزا، ومعه إضافة Neovim إن كان عندك:

</div>

```sh
dabt add search
yusr احمد notes/
```

<div dir="rtl">

النسخة الجاهزة في [صفحة الإصدارات](https://github.com/bilarabiya/yusr/releases)، لأجهزة إنتل و AMD ذات 64 بت، وتعمل على أي توزيعة. ويبنيها الملف `release/build.sh`. ولبنائها بنفسك تحتاج إلى Rust:

</div>

```sh
cargo install --git https://github.com/bilarabiya/yusr yusr
```

<div dir="rtl">

يبحث في المجلد الحالي إن لم تذكر مكانا، ويقرأ ملفات UTF-8 و UTF-16 والملفات العربية القديمة بترميز Windows 1256.

1. <code dir="ltr">--word</code> الكلمة كاملة فقط.
2. <code dir="ltr">--strict</code> طابق الحروف كما هي، وتجاهل التشكيل والتطويل وشكل الأرقام فقط.
3. <code dir="ltr">--count</code> عدد السطور في كل ملف، و <code dir="ltr">--files</code> أسماء الملفات فقط.
4. <code dir="ltr">--names</code> ابحث في أسماء الملفات لا في محتواها: يجد <code dir="ltr">yusr --names "احمد تقرير"</code> الملف <code dir="ltr">تقرير أحمد.pdf</code>.
5. <code dir="ltr">--json</code> نتيجة في كل سطر، للبرامج الأخرى.
6. <code dir="ltr">--all</code> ابحث أيضا في الملفات المخفية وما يستثنيه <code dir="ltr">.gitignore</code>.

## في SQLite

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

للمطابقة الدقيقة اكتب <code dir="ltr">tokenize = 'yusr strict'</code>. وللأعمدة العادية استعمل الدالة <code dir="ltr">yusr_normalize(text)</code> في المقارنة والفهارس.

الجدول الموجود لا يتغير محلله، فأنشئ جدولا جديدا وانقل إليه النص:

</div>

```sql
CREATE VIRTUAL TABLE notes_new USING fts5(body, tokenize = 'yusr');
INSERT INTO notes_new (rowid, body) SELECT rowid, body FROM notes;
```

<div dir="rtl">

يجد البحث عن `مكتبة` الكلمات «المكتبة» و«بالمكتبة» و«للمكتبة» أيضا، والعكس صحيح. ويجد `قال` كلمة «وقال»، و`مدة` كلمة «لمدة». ولا تُفصل الحروف التي هي من أصل الكلمة، فلا يجد `طاقة` كلمة «بطاقة»، ولا يجد `له` كلمة «الله». ومع `strict` لا يُفصل شيء.

إن وجدت كلمة فُصلت خطأ فأضفها إلى `tests/words/attached.tsv` وأرسلها.

إن كان عندك جدول من نسخة 0.1.1 أو أقدم فأعد بناءه مرة واحدة قبل أن تعدل فيه، لأن فصل الحروف تغيّر:

</div>

```sql
INSERT INTO notes(notes) VALUES ('rebuild');
```

<div dir="rtl">

حمّل الإضافة في كل اتصال يستعمل الجدول، وإلا فلن يعرف SQLite المحلل.

## في المتصفح

إضافة لكروم وفايرفوكس تفتح شريط بحث صغيرا في الصفحة، بزرها أو بالاختصار `Alt+Shift+F`. لا ترى الإضافة صفحة إلا حين تفتح الشريط فيها، ولا تحفظ شيئا ولا ترسل شيئا.

لم تُنشر في متاجر الإضافات بعد. لبنائها تحتاج Node و pnpm وهدف `wasm32-unknown-unknown` للغة Rust:

</div>

```sh
cd extension
pnpm install
pnpm build
```

<div dir="rtl">

في كروم افتح `chrome://extensions` وفعّل وضع المطور ثم حمّل المجلد `extension/dist`. وفي فايرفوكس افتح `about:debugging#/runtime/this-firefox` واختر الملف `extension/dist/manifest.json`، ويبقى حتى تغلق المتصفح.

لا تبحث الإضافة في الإطارات داخل الصفحة ولا ملفات PDF ولا حقول الكتابة.

## في Neovim

ابحث بـ `/` أو `?` كعادتك، فيجد `احمد` كلمة «أَحْمَد». وتعمل `n` و `N` والتلوين و <code dir="ltr">:%s//</code> كما هي، ولا يتغير البحث باللاتينية. لا تحتاج الإضافة إلى بناء شيء، وتحتاج إلى Neovim 0.9 أو أحدث. مع lazy.nvim:

</div>

```lua
{ "bilarabiya/yusr", lazy = false }
```

<div dir="rtl">

<code dir="ltr">:Yusr strict</code> للمطابقة الدقيقة، و <code dir="ltr">:Yusr off</code> لإيقافها، و <code dir="ltr">:Yusr forgiving</code> للعودة.

تطفئ الإضافة الخيار `arabicshape`، لأن Neovim يخلط معه بين «سلام» و«سلم» في البحث. فإن كانت طرفيتك لا تصل الحروف العربية بنفسها فستظهر منفصلة.

لا تشمل الإضافة الأمر <code dir="ltr">:s/كلمة/</code> المكتوب مباشرة، فابحث أولا ثم استعمل <code dir="ltr">:%s//</code>.

ومع [Telescope](https://github.com/nvim-telescope/telescope.nvim) يبحث <code dir="ltr">:Telescope yusr</code> في ملفات المشروع كلها. يحتاج إلى الأمر `yusr` المذكور أعلاه، وإلى Neovim 0.11 أو أحدث. ويفتح <code dir="ltr">:Telescope yusr files</code> الملفات بأسمائها، مثل `find_files` لكنه يجد <code dir="ltr">تقرير أحمد.pdf</code> إن كتبت `تقرير احمد`، ولا يحتاج إلى الأمر `yusr`. ولربطهما بمفتاحين:

</div>

```lua
vim.keymap.set("n", "<leader>/", "<cmd>Telescope yusr<cr>")
vim.keymap.set("n", "<C-p>", "<cmd>Telescope yusr files<cr>")
```

<div dir="rtl">

## ما يَعُدّه يُسر متساويا

1. الحروف مع التشكيل أو التطويل وبدونهما.
2. أ إ آ ا، و ة ه، و ى ي، و ؤ و، و ئ ي، وتُهمل الهمزة المفردة ء.
3. الأرقام ٠١٢ و 012.
4. الحروف اللاتينية الكبيرة والصغيرة، و é مع e.
5. علامات الترقيم والمسافات.

لهذا قد يجمع البحث كلمتين مختلفتين مثل «على» و«علي». استعمل <code dir="ltr">--strict</code> حين يهمك الفرق.

## حدود معروفة

1. في SQLite قد لا تُفصل الحروف و ف ب ك ل عن كلمة نادرة من حرفين أو ثلاثة، وقد تُفصل خطأ من اسم أجنبي نادر. أما الأمر `yusr` فيبحث داخل الكلمات.
2. لا يبحث بالجذر أو الجمع، فلا يجد `كتاب` كلمة «كتب».
3. جُرّب على لينكس فقط حتى الآن.

يعتمد يُسر على [nass](https://github.com/samt-qa/nass) في توحيد الحروف.

</div>

<br>

<div align="center" dir="rtl">

جزء من [بالعربية](https://github.com/bilarabiya) · رخصة MIT

</div>
