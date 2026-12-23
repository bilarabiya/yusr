# Yusr in the browser

Status: first version.

## Why

Find in page is the search everyone uses, and it often misses Arabic written with diacritics, hamza, tatweel or Arabic digits.

## What it does

1. A toolbar button, or Alt+Shift+F, opens a small find bar on the page.
2. It marks every match, shows the count, and moves with Enter and Shift+Enter. Escape closes it.
3. Two switches: whole word, and strict.
4. Arabic or English, following the browser.

## Decisions

1. The same Rust core, compiled to WebAssembly, so the browser, the terminal and SQLite agree.
2. Matching runs in the background page, because a website's own security rules can block WebAssembly inside the page.
3. Only `activeTab` and `scripting` permissions. The extension sees a page only after the button or shortcut is used, keeps nothing, and sends nothing over the network.
4. Marks use the browser's highlight feature, so the page itself is not changed and Arabic letters stay joined.
5. Text is compared block by block, so a match can cross bold text or a link, but not two paragraphs.

## Not yet

Frames inside the page, PDF files, text fields, and pages where browsers do not allow extensions.
