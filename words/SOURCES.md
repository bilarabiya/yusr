# Words with attached letters

`make.py` writes the three lists in `crates/core/src/words`. They say when و ف ب ك ل at the start of a word is attached to it, and when it belongs to it.

1. `whole.txt`: words that are never cut, such as برنامج.
2. `short.txt`: words of two or three letters that may follow an attached letter, such as مصر.
3. `joined.txt`: words that are cut although what remains is not in `short.txt`.

Any other word is cut when at least four letters remain.

The words and their counts come from `common.tsv` in [imla](https://github.com/bilarabiya/imla), counted in 53,578 articles of the Arabic Wikipedia. The choice is made from how often related forms appear: البرنامج is common, so the ب of برنامج belongs to it. The imla dictionary is used only to teach and measure this choice. Each half of the words is judged by what was learned from the other half.

Corrections go in `tests/words/attached.tsv` and always win. After adding one, build the SQLite extension and imla, then run:

```sh
python3 words/make.py ../imla target/release/libyusr
```

Share of the words that begin with one of these letters, before and after these lists:

1. Printed books, 184,969 words: missed 9.65% to 1.71%, wrongly cut 3.48% to 1.34%.
2. Official documents, 597,107 words: missed 7.11% to 1.27%, wrongly cut 4.04% to 0.67%.

The dictionary is the judge here, and words it cannot decide are left out of both. A few very common words it judges wrongly, such as بما and لان, were read and are not counted as mistakes.
