if vim.g.loaded_yusr then
  return
end
vim.g.loaded_yusr = true
require("yusr").start()
