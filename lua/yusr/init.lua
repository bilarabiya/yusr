local M = {}

local letters = require("yusr.letters")
local tables = {}

M.mode = "forgiving"

local function chars(text)
  return text:gmatch("[%z\1-\127\194-\244][\128-\191]*")
end

local function prepare(mode)
  if tables[mode] then
    return tables[mode]
  end
  local t = { group = {}, plain = {}, pairs = {}, dropped = {}, filler = "" }
  for c in chars(letters[mode].dropped) do
    t.dropped[c] = true
    if vim.fn.strcharlen("ب" .. c) == 2 then
      t.filler = t.filler .. c
    end
  end
  for key, same in pairs(letters[mode].same) do
    local group = same:find(key, 1, true) and same or key .. same
    if vim.fn.strchars(key) == 1 then
      t.group[key] = group
    else
      t.pairs[key] = same
    end
    for c in chars(same) do
      t.plain[c] = key
    end
  end
  tables[mode] = t
  return t
end

local function arabic(c)
  local code = vim.fn.char2nr(c)
  return code >= 0x0600 and code <= 0x06FF
    or code >= 0x0750 and code <= 0x077F
    or code >= 0x0870 and code <= 0x08FF
    or code >= 0xFB50 and code <= 0xFDFF
    or code >= 0xFE70 and code <= 0xFEFC
end

local function pieces(pattern)
  local all, out, i, level = {}, {}, 1, vim.o.magic and "m" or "M"
  for c in chars(pattern) do
    all[#all + 1] = c
  end
  while i <= #all do
    local c, last = all[i], i
    if c == "\\" and all[i + 1] then
      last = i + 1
      if all[last]:find("^[vmMV]$") then
        level = all[last]
      elseif all[last] == "%" and all[last + 1] == "[" or all[last] == "_" and all[last + 1] then
        last = last + 1
      end
    end
    local opens = all[last] == "[" and (last == i) == (level == "v" or level == "m")
    if opens or all[last] == "[" and all[last - 1] == "_" then
      local stop = last + 1
      if all[stop] == "^" then
        stop = stop + 1
      end
      stop = stop + 1
      while all[stop] and all[stop] ~= "]" do
        stop = stop + 1
      end
      if all[stop] then
        last = stop
      end
    end
    out[#out + 1] = { text = table.concat(all, "", i, last), level = level }
    i = last + 1
  end
  return out
end

local function repeats(piece)
  if not piece then
    return false
  end
  local text, level = piece.text, piece.level
  if level == "v" then
    return text:find("^[*+=?{@]$") ~= nil
  end
  return text:find("^\\[+=?{@]$") ~= nil or text == (level == "m" and "*" or "\\*")
end

function M.pattern(typed, mode)
  local t = prepare(mode or M.mode)
  local list, found, escaped = {}, false, typed:find("\\", 1, true)
  for _, piece in ipairs(pieces(typed)) do
    local known = t.plain[piece.text] or piece.text
    if arabic(piece.text) then
      found = true
    end
    if not (t.dropped[piece.text] and arabic(piece.text)) then
      if #known > 0 and arabic(piece.text) and vim.fn.strchars(known) > 1 then
        for c in chars(known) do
          list[#list + 1] = { text = c, level = piece.level, letter = true }
        end
      else
        local digit = known:find("^%d$") and (known ~= piece.text or not escaped)
        list[#list + 1] = { text = known, level = piece.level, letter = arabic(known) or digit }
      end
    end
  end
  if not found or #list == 0 then
    return typed
  end

  local out = { "\\%#=2\\Z" }
  local i = 1
  while i <= #list do
    local piece, after = list[i], list[i + 1]
    if not piece.letter then
      out[#out + 1] = piece.text
    else
      local level = piece.level
      local open, star = "[", "*"
      if level == "M" or level == "V" then
        open, star = "\\[", "\\*"
      end
      local filler = open .. t.filler .. "]" .. star
      local function one(p)
        local group = t.group[p.text]
        return group and open .. group .. "]" or p.text
      end
      local joined = after and after.letter and t.pairs[piece.text .. after.text]
      if joined and not repeats(list[i + 2]) then
        local sep = level == "v" and "|" or "\\|"
        out[#out + 1] = (level == "v" and "%(" or "\\%(") .. one(piece) .. filler .. one(after) .. sep .. open .. joined .. "]" .. (level == "v" and ")" or "\\)")
        i = i + 1
        after = list[i + 1]
      else
        out[#out + 1] = one(piece)
      end
      if after and after.letter then
        out[#out + 1] = filler
      end
    end
    i = i + 1
  end
  return table.concat(out)
end

function M.fold(text, mode)
  if not text:find("[\216-\239]") then
    return text
  end
  local t = prepare(mode or M.mode)
  local out, from, to, at = {}, {}, {}, 1
  for c in chars(text) do
    local stop = at + #c - 1
    if t.dropped[c] then
      if #to > 0 then
        for i = #to, 1, -1 do
          if to[i] ~= at - 1 then
            break
          end
          to[i] = stop
        end
      end
    else
      local plain = t.plain[c] or c
      out[#out + 1] = plain
      for _ = 1, #plain do
        from[#from + 1] = at
        to[#to + 1] = stop
      end
    end
    at = stop + 1
  end
  return table.concat(out), from, to
end

local typed, shown, last

local function searching()
  local kind = vim.fn.getcmdtype()
  return M.mode ~= "off" and (kind == "/" or kind == "?")
end

local function hide()
  if shown then
    pcall(vim.fn.matchdelete, shown.id, shown.window)
    shown = nil
  end
end

local function preview()
  hide()
  if not searching() or not vim.o.incsearch then
    return
  end
  local line = vim.fn.getcmdline()
  local pattern = M.pattern(line)
  if pattern ~= line and pcall(vim.fn.match, "", pattern) then
    local window = vim.api.nvim_get_current_win()
    local ok, id = pcall(vim.fn.matchadd, "IncSearch", pattern, 20)
    if ok and id > 0 then
      shown = { id = id, window = window }
    end
  end
  vim.cmd.redraw()
end

local function report()
  local kind = vim.v.searchforward == 1 and "/" or "?"
  local ok, count = pcall(vim.fn.searchcount, { maxcount = 999, timeout = 50 })
  local place = ""
  if ok and count.total and count.total > 0 then
    place = ("  [%d/%s]"):format(count.current, count.incomplete > 0 and ">" .. count.maxcount or count.total)
  end
  vim.api.nvim_echo({ { kind .. last.typed .. place } }, false, {})
end

local function missing()
  return vim.v.errmsg:find("^E48[456]") ~= nil
end

function M.line()
  typed = vim.fn.getcmdline()
  vim.v.errmsg = ""
  return M.pattern(typed)
end

local function enter()
  if searching() then
    local line = vim.fn.getcmdline()
    if M.pattern(line) ~= line then
      return "<C-\\>ev:lua.require'yusr'.line()<CR><CR>"
    end
  end
  return "<CR>"
end

local function leave()
  hide()
  if not typed then
    return
  end
  local words = typed
  typed = nil
  vim.schedule(function()
    last = { typed = words, pattern = vim.fn.getreg("/") }
    vim.fn.histdel("/", -1)
    vim.fn.histadd("/", words)
    if missing() then
      vim.api.nvim_echo({ { "E486: Pattern not found: " .. words, "ErrorMsg" } }, false, {})
    elseif vim.v.errmsg == "" then
      report()
    end
  end)
end

local function again(key)
  if last and (key == "n" or key == "N") and vim.fn.mode():find("^[nvV\22]") and vim.fn.getreg("/") == last.pattern then
    vim.v.errmsg = ""
    vim.schedule(function()
      if vim.fn.mode():find("^[nvV\22]") and vim.v.errmsg == "" then
        report()
      end
    end)
  end
end

local shaped

local function set(mode)
  if mode ~= "forgiving" and mode ~= "strict" and mode ~= "off" then
    vim.api.nvim_echo({ { "yusr: choose forgiving, strict or off", "ErrorMsg" } }, false, {})
    return
  end
  if mode == "off" then
    vim.o.arabicshape = shaped
  else
    vim.o.arabicshape = false
  end
  M.mode = mode
  vim.api.nvim_echo({ { "yusr: " .. mode } }, false, {})
end

function M.start()
  shaped = vim.o.arabicshape
  vim.o.arabicshape = false
  vim.on_key(again, vim.api.nvim_create_namespace("yusr"))
  local group = vim.api.nvim_create_augroup("yusr", {})
  vim.api.nvim_create_autocmd("CmdlineChanged", { group = group, pattern = { "/", "?" }, callback = preview })
  vim.api.nvim_create_autocmd("CmdlineLeave", { group = group, pattern = { "/", "?" }, callback = leave })
  vim.keymap.set("c", "<CR>", enter, { expr = true, desc = "Search Arabic however it was written" })
  vim.api.nvim_create_user_command("Yusr", function(command)
    set(command.args ~= "" and command.args or M.mode)
  end, {
    nargs = "?",
    complete = function()
      return { "forgiving", "strict", "off" }
    end,
  })
end

return M
