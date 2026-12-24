vim.opt.rtp:prepend(".")
vim.cmd.runtime("plugin/yusr.lua")
local yusr = require("yusr")
local failed = 0

local function same(got, want, about)
  if not vim.deep_equal(got, want) then
    failed = failed + 1
    print(("%s\n  want %s\n  got  %s"):format(about, vim.inspect(want), vim.inspect(got)))
  end
end

local function finds(text, words, mode)
  return vim.fn.matchstr(text, yusr.pattern(words, mode))
end

for line in io.lines("tests/words/pairs.tsv") do
  local kind, text, words = unpack(vim.split(line, "\t"))
  if words:find("[\216-\219]") then
    same(finds(text, words, "forgiving") ~= "", kind ~= "neither", line .. " forgiving")
    same(finds(text, words, "strict") ~= "", kind == "both", line .. " strict")
  end
end

for _, case in ipairs({
  { "ذهب أَحْمَدُ إلى", "احمد", "أَحْمَدُ" },
  { "وأحمد", "\\<احمد", "" },
  { "إن أحمد هنا", "\\<احمد\\>", "أحمد" },
  { "أحمد", "\\v(احمد|علي)$", "أحمد" },
  { "أحمد", "\\Vاحمد", "أحمد" },
  { "مررررت", "مر*ت", "مررررت" },
  { "مررررت", "\\vمر+ت", "مررررت" },
  { "مررررت", "مر\\+ت", "مررررت" },
  { "أحمد علي", "^احمد .*ي", "أحمد علي" },
  { "السلام", "سلام", "سلام" },
  { "سـلَاـم", "سلام", "سـلَاـم" },
  { "ﺳﻼﻡ", "سلام", "ﺳﻼﻡ" },
  { "سلام", "ﺳﻼﻡ", "سلام" },
  { "سلم", "سلام", "" },
  { "سلام", "سلم", "" },
  { "سَلَأْم", "سلام", "سَلَأْم" },
  { "سنة ٢٠٠٤", "سنة 2004", "سنة ٢٠٠٤" },
  { "سنة 2004", "سنه ٢٠٠٤", "سنة 2004" },
  { "كتابي", "[كق]تاب", "كتاب" },
  { "أ[ب", "ا\\[ب", "أ[ب" },
}) do
  same(finds(case[1], case[2]), case[3], case[2])
end
for line in io.lines("tests/words/pairs.tsv") do
  local kind, text, words = unpack(vim.split(line, "\t"))
  if text:find("[\216-\219]") and words:find("[\216-\219]") then
    same(yusr.fold(text, "forgiving") == yusr.fold(words, "forgiving"), kind ~= "neither", line .. " fold")
    same(yusr.fold(text, "strict") == yusr.fold(words, "strict"), kind == "both", line .. " strict fold")
  end
end
local folded, from, to = yusr.fold("a أَح.md", "forgiving")
same(folded, "a اح.md", "folded")
same({ from[3], to[4], from[5], to[6], from[7] }, { 3, 6, 7, 8, 9 }, "places in the original")
same(yusr.fold("plain.txt"), "plain.txt", "Latin is not touched")
same(yusr.pattern("hello \\d\\{2}"), "hello \\d\\{2}", "Latin is left alone")
same(yusr.pattern(""), "", "nothing typed")

local function press(keys)
  vim.api.nvim_feedkeys(vim.api.nvim_replace_termcodes(keys, true, true, true), "mtx", false)
  vim.wait(20)
end

vim.api.nvim_buf_set_lines(0, 0, -1, false, { "بداية", "أَحْمَد هنا", "hello", "ثم إحمد و احمد" })
press("gg/احمد<CR>")
same(vim.api.nvim_win_get_cursor(0)[1], 2, "search goes to the first match")
same(vim.fn.histget("/", -1), "احمد", "history keeps what was typed")
press("n")
same(vim.api.nvim_win_get_cursor(0)[1], 4, "n goes on")
press("N")
same(vim.api.nvim_win_get_cursor(0)[1], 2, "N goes back")
press("G$?احمد<CR>")
same(vim.api.nvim_win_get_cursor(0)[1], 4, "backward search")
press("gg/hello<CR>")
same(vim.api.nvim_win_get_cursor(0)[1], 3, "Latin search is as before")
press("gg/احمد<CR>")
vim.cmd("silent %s//س/g")
same(vim.api.nvim_buf_get_lines(0, 0, -1, false), { "بداية", "س هنا", "hello", "ثم س و س" }, "substitute uses the last search")
press("u")
press("ggd/احمد<CR>")
same(vim.api.nvim_buf_get_lines(0, 0, 1, false), { "أَحْمَد هنا" }, "works after an operator")
press("gg/زرافة<CR>")
same(vim.fn.histget("/", -1), "زرافة", "history after a miss")
same(vim.fn.getmatches(), {}, "no marks are left behind")
vim.cmd("Yusr wrong")
same(yusr.mode, "forgiving", "an unknown mode changes nothing")
same(vim.o.arabicshape, false, "shaping is left to the terminal")
vim.cmd("Yusr off")
same(vim.o.arabicshape, true, "off puts shaping back")
same(pcall(vim.cmd, "/احمدد"), false, "off leaves the search alone")

print(failed == 0 and "neovim: all good" or failed .. " failed")
os.exit(failed == 0 and 0 or 1)
