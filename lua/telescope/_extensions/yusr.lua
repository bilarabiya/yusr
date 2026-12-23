local finders = require("telescope.finders")
local pickers = require("telescope.pickers")
local sorters = require("telescope.sorters")
local state = require("telescope.actions.state")
local set = require("telescope.actions.set")
local config = require("telescope.config").values

local settings = { command = "yusr", before = 60, after = 300 }

local function edge(text, at)
  if at <= 0 then
    return 0
  end
  if at >= #text then
    return #text
  end
  return at + vim.str_utf_start(text, at + 1)
end

local function display(entry)
  local head = ("%s:%d │ "):format(entry.filename, entry.lnum)
  local first = entry.matches[1].start
  local from, to = edge(entry.text, first - settings.before), edge(entry.text, first + settings.after)
  if first <= settings.before then
    from = 0
  end
  local marks = {
    { { 0, #entry.filename }, "TelescopeResultsIdentifier" },
    { { #entry.filename + 1, #head - #" │ " }, "TelescopeResultsLineNr" },
  }
  for _, match in ipairs(entry.matches) do
    if match.start >= from and match["end"] <= to then
      marks[#marks + 1] = { { #head + match.start - from, #head + match["end"] - from }, "TelescopeMatching" }
    end
  end
  return head .. entry.text:sub(from + 1, to):gsub("%c", " "), marks
end

local function maker(cwd)
  return function(line)
    local ok, row = pcall(vim.json.decode, line)
    if not ok or type(row) ~= "table" or not row.matches or not row.matches[1] then
      return nil
    end
    return {
      value = row,
      ordinal = row.path .. ":" .. row.line .. ":" .. row.text,
      display = display,
      filename = row.path,
      path = vim.startswith(row.path, "/") and row.path or vim.fs.joinpath(cwd, row.path),
      cwd = cwd,
      lnum = row.line,
      col = row.matches[1].start + 1,
      colend = row.matches[1]["end"] + 1,
      text = row.text,
      matches = row.matches,
    }
  end
end

local function search(opts)
  opts = opts or {}
  local command = opts.command or settings.command
  if vim.fn.executable(command) == 0 then
    vim.notify("yusr: the yusr command is not installed, see the README", vim.log.levels.ERROR)
    return
  end
  local cwd = opts.cwd and vim.fs.normalize(opts.cwd) or vim.uv.cwd()
  local mode = opts.mode or require("yusr").mode

  pickers
    .new(opts, {
      prompt_title = "Yusr",
      finder = finders.new_job(function(prompt)
        if not prompt or vim.trim(prompt) == "" then
          return nil
        end
        local args = { command, "--json" }
        if mode == "strict" then
          args[#args + 1] = "--strict"
        end
        if opts.word then
          args[#args + 1] = "--word"
        end
        if opts.all then
          args[#args + 1] = "--all"
        end
        return vim.list_extend(args, { "--", prompt, "." })
      end, maker(cwd), nil, cwd),
      previewer = config.grep_previewer(vim.tbl_extend("force", opts, { cwd = cwd })),
      sorter = sorters.empty(),
      push_cursor_on_edit = true,
      attach_mappings = function()
        local chosen
        set.edit:enhance({
          pre = function()
            chosen = state.get_selected_entry()
          end,
          post = function()
            if chosen and vim.api.nvim_buf_get_name(0) == vim.fn.resolve(chosen.path) then
              pcall(vim.api.nvim_win_set_cursor, 0, { chosen.lnum, chosen.col - 1 })
            end
          end,
        })
        return true
      end,
    })
    :find()
end

local function files(opts)
  opts = opts or {}
  local yusr = require("yusr")
  local mode = opts.mode or yusr.mode
  local fold = mode == "off" and function(text)
    return text
  end or function(text)
    return yusr.fold(text, mode)
  end
  local sorter = opts.sorter or config.file_sorter(opts)
  local score, highlight = sorter.scoring_function, sorter.highlighter
  sorter.scoring_function = function(self, prompt, line, ...)
    return score(self, (fold(prompt)), (fold(line)), ...)
  end
  sorter.highlighter = highlight
    and function(self, prompt, line)
      local plain, from, to = fold(line)
      local places = highlight(self, (fold(prompt)), plain)
      if not from or not places then
        return places
      end
      local out = {}
      for _, place in ipairs(places) do
        local start = type(place) == "table" and place.start or place
        local finish = type(place) == "table" and place.finish or place
        if from[start] and to[finish] then
          out[#out + 1] = { start = from[start], finish = to[finish], highlight = type(place) == "table" and place.highlight or nil }
        end
      end
      return out
    end
  require("telescope.builtin").find_files(vim.tbl_extend("keep", { sorter = sorter }, opts))
end

return require("telescope").register_extension({
  setup = function(options)
    settings = vim.tbl_extend("force", settings, options or {})
  end,
  exports = { yusr = search, files = files },
})
