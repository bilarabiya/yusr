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

vim.fn.delete(folder, "rf")
print(failed == 0 and "telescope: all good" or failed .. " failed")
os.exit(failed == 0 and 0 or 1)
