for _, folder in ipairs({ ".", arg[1], arg[2] }) do
  vim.opt.rtp:prepend(vim.fn.fnamemodify(folder, ":p"))
end
local command = vim.fn.fnamemodify(arg[3], ":p")
vim.cmd.runtime("plugin/yusr.lua")
vim.cmd.runtime("plugin/telescope.lua")
vim.o.columns, vim.o.lines, vim.o.swapfile = 160, 40, false
require("telescope").setup({ extensions = { yusr = { command = command } } })

local failed = 0
local function same(got, want, about)
  if not vim.deep_equal(got, want) then
    failed = failed + 1
    print(("%s\n  want %s\n  got  %s"):format(about, vim.inspect(want), vim.inspect(got)))
  end
end

local folder = vim.fn.tempname()
vim.fn.mkdir(folder .. "/sub", "p")
vim.fn.writefile({ "first", "ذهب أَحْمَد إلى", "plain --json" }, folder .. "/a.txt")
vim.fn.writefile({ ("س"):rep(5000) .. " إحمد " .. ("ص"):rep(5000), "\tاحمد" }, folder .. "/sub/ملف طويل.txt")
vim.fn.writefile({ "احمد" }, folder .. "/.hidden")
vim.cmd.cd(folder)

local state = require("telescope.actions.state")
local function ask(words, opts)
  if opts then
    require("telescope").extensions.yusr.yusr(opts)
  else
    vim.cmd("Telescope yusr")
  end
  local buffer
  vim.wait(2000, function()
    buffer = vim.api.nvim_get_current_buf()
    return vim.bo[buffer].filetype == "TelescopePrompt"
  end)
  local picker = state.get_current_picker(buffer)
  picker:set_prompt(words)
  local found, count, still = {}, -1, 0
  vim.wait(3000, function()
    local now = picker.manager and picker.manager:num_results() or 0
    still = now == count and still + 1 or 0
    count = now
    return still > 12
  end, 25)
  for entry in picker.manager:iter() do
    local text, marks = entry:display()
    local shown = {}
    for _, mark in ipairs(marks) do
      if mark[2] == "TelescopeMatching" then
        shown[#shown + 1] = text:sub(mark[1][1] + 1, mark[1][2])
      end
    end
    same(vim.fn.strchars(text) < 400 and not text:find("\t"), true, "the shown line is short and clean")
    same(vim.fn.iconv(text, "utf-8", "utf-16le") ~= "", true, "no letter is cut in half")
    found[#found + 1] = entry.filename .. ":" .. entry.lnum .. ":" .. table.concat(shown, ",")
  end
  table.sort(found)
  return found, buffer
end

local function close(buffer)
  require("telescope.actions").close(buffer)
end

local found, buffer = ask("احمد")
same(found, { "a.txt:2:أَحْمَد", "sub/ملف طويل.txt:1:إحمد", "sub/ملف طويل.txt:2:احمد" }, "every spelling is found")
require("telescope.actions").select_default(buffer)
vim.wait(100)
same(vim.fn.expand("%:t"), "a.txt", "opens the file")
same(vim.api.nvim_win_get_cursor(0), { 2, #"ذهب " }, "on the word")

found, buffer = ask("احمد", { mode = "strict" })
same(found, { "sub/ملف طويل.txt:2:احمد" }, "strict")
close(buffer)
found, buffer = ask("--json", {})
same(found, { "a.txt:3:json" }, "words that look like an option")
close(buffer)
found, buffer = ask("احمد", { mode = "strict" })
require("telescope.actions").select_vertical(buffer)
vim.wait(100)
same({ vim.fn.expand("%:t"), vim.api.nvim_win_get_cursor(0) }, { "ملف طويل.txt", { 2, 1 } }, "opens in a split")
found, buffer = ask("احمد", { all = true, mode = "strict" })
same(found, { ".hidden:1:احمد", "sub/ملف طويل.txt:2:احمد" }, "hidden files when asked")
close(buffer)
found, buffer = ask("  ", {})
same(found, {}, "nothing typed")
close(buffer)

local function pick(words, opts)
  require("telescope").extensions.yusr.files(opts or {})
  vim.wait(2000, function()
    return vim.bo.filetype == "TelescopePrompt"
  end)
  local prompt = vim.api.nvim_get_current_buf()
  local picker = state.get_current_picker(prompt)
  picker:set_prompt(words)
  vim.wait(500)
  local names = {}
  for entry in picker.manager:iter() do
    names[#names + 1] = entry[1]:gsub("^%./", "")
  end
  table.sort(names)
  local marks = {}
  local lines = vim.api.nvim_buf_get_lines(picker.results_bufnr, 0, -1, false)
  for _, mark in ipairs(vim.api.nvim_buf_get_extmarks(picker.results_bufnr, -1, 0, -1, { details = true })) do
    if mark[4].hl_group == "TelescopeMatching" then
      marks[#marks + 1] = { mark[2], mark[3], mark[4].end_col }
    end
  end
  table.sort(marks, function(a, b)
    return a[1] < b[1] or a[1] == b[1] and a[2] < b[2]
  end)
  local text, at = "", nil
  for _, mark in ipairs(marks) do
    if mark[2] ~= at then
      text = text .. lines[mark[1] + 1]:sub(mark[2] + 1, mark[3])
    end
    at = mark[2]
  end
  close(prompt)
  return names, text
end

vim.fn.writefile({}, folder .. "/تقرير أَحْمَد.pdf")
vim.fn.writefile({}, folder .. "/keymaps.lua")
local names, lit = pick("تقرير احمد")
same(names, { "تقرير أَحْمَد.pdf" }, "finds the file name")
same(lit, "تقرير أَحْمَد", "lights the letters with their marks")
same(pick("تقرير احمد", { mode = "strict" }), {}, "strict names")
same(pick("kymps"), { "keymaps.lua" }, "Latin stays fuzzy")
same(#pick(""), 4, "all files at first")

vim.fn.delete(folder, "rf")
print(failed == 0 and "telescope: all good" or failed .. " failed")
os.exit(failed == 0 and 0 or 1)
