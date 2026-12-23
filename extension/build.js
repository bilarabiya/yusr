import { execFileSync } from "node:child_process";
import { cpSync, mkdirSync, rmSync, copyFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, "..");
const out = join(here, "dist");

execFileSync("cargo", ["build", "-q", "--release", "-p", "yusr-web", "--target", "wasm32-unknown-unknown", "--target-dir", "target/web"], { cwd: root, stdio: "inherit" });
rmSync(out, { recursive: true, force: true });
mkdirSync(out);
cpSync(join(here, "src"), out, { recursive: true });
copyFileSync(join(root, "target/web/wasm32-unknown-unknown/release/yusr_web.wasm"), join(out, "yusr.wasm"));
copyFileSync(join(root, "LICENSE"), join(out, "LICENSE"));
copyFileSync(join(root, "THIRD_PARTY.md"), join(out, "THIRD_PARTY.md"));
console.log(`Built ${out}`);
