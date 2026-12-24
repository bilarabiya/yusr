if vim.g.loaded_yusr or vim.fn.has("nvim-0.9") == 0 then
  return
end
vim.g.loaded_yusr = true
require("yusr").start()
