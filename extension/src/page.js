(() => {
  if (globalThis.yusrOpen) return globalThis.yusrOpen();

  const api = globalThis.browser ?? globalThis.chrome;
  const say = (key, values) => api.i18n.getMessage(key, values);
  const SKIP = new Set(["SCRIPT", "STYLE", "NOSCRIPT", "TEMPLATE", "TEXTAREA", "SELECT", "INPUT", "IFRAME", "OBJECT", "CANVAS", "VIDEO", "AUDIO"]);
  const MOST = 20000;

  let host, box, label, whole, strict;
  let ranges = [];
  let more = false;
  let now = -1;
  let turn = 0;
  let timer;

  function read() {
    const parts = [];
    const nodes = [];
    let at = 0;
    const add = (s) => {
      parts.push(s);
      at += s.length;
    };
    const walk = (node) => {
      if (node.nodeType === Node.TEXT_NODE) {
        nodes.push({ node, at });
        add(node.data.replace(/[\n\r]/g, " "));
        return;
      }
      if (node.nodeType !== Node.ELEMENT_NODE || node === host || SKIP.has(node.tagName)) return;
      if (node.tagName === "BR") return add("\n");
      const style = getComputedStyle(node);
      if (style.display === "none") return;
      const shown = style.visibility === "visible";
      const block = !/^(inline$|contents|ruby)/.test(style.display);
      if (block) add("\n");
      for (const child of node.childNodes) if (shown || child.nodeType === Node.ELEMENT_NODE) walk(child);
      if (block) add("\n");
    };
    if (document.body) walk(document.body);
    return { text: parts.join(""), nodes };
  }

  function rangesOf(places, nodes) {
    const out = [];
    let i = 0;
    const spot = (at, end) => {
      while (i + 1 < nodes.length && (end ? nodes[i + 1].at < at : nodes[i + 1].at <= at)) i++;
      return [nodes[i].node, at - nodes[i].at];
    };
    for (let k = 0; k < places.length && out.length < MOST; k += 2) {
      const r = document.createRange();
      try {
        r.setStart(...spot(places[k], false));
        r.setEnd(...spot(places[k + 1], true));
      } catch {
        continue;
      }
      out.push(r);
    }
    return out;
  }

  function mark() {
    const all = new Highlight();
    for (const r of ranges) all.add(r);
    CSS.highlights.set("yusr-all", all);
    const one = new Highlight();
    if (ranges[now]) one.add(ranges[now]);
    one.priority = 1;
    CSS.highlights.set("yusr-now", one);
  }

  function clear() {
    CSS.highlights.delete("yusr-all");
    CSS.highlights.delete("yusr-now");
  }

  function show() {
    mark();
    label.textContent = !box.value ? "" : ranges.length ? say("count", [String(now + 1), `${ranges.length}${more ? "+" : ""}`]) : say("none");
    const r = ranges[now];
    if (!r) return;
    const rect = r.getBoundingClientRect();
    if (rect.top < 80 || rect.bottom > innerHeight - 40 || rect.left < 0 || rect.right > innerWidth) {
      r.startContainer.parentElement?.scrollIntoView({ block: "center", inline: "nearest" });
    }
  }

  async function search() {
    const mine = ++turn;
    const words = box.value;
    const { text, nodes } = words ? read() : { text: "", nodes: [] };
    let answer = { places: [] };
    if (words && nodes.length) {
      try {
        answer = await api.runtime.sendMessage({ kind: "find", text, words, strict: strict.checked, whole: whole.checked });
      } catch {
        answer = { failed: true };
      }
    }
    if (mine !== turn || !host.isConnected) return;
    ranges = rangesOf(answer?.places ?? [], nodes);
    more = (answer?.places?.length ?? 0) / 2 > MOST;
    const from = ranges.findIndex((r) => r.getBoundingClientRect().bottom > 0);
    now = ranges.length ? Math.max(from, 0) : -1;
    show();
    if (!answer || answer.failed) label.textContent = say("failed");
  }

  function move(step) {
    if (!ranges.length) return;
    if (!ranges[now].startContainer.isConnected) return void search();
    now = (now + step + ranges.length) % ranges.length;
    show();
  }

  function close() {
    turn++;
    clearTimeout(timer);
    clear();
    ranges = [];
    host.remove();
  }

  function make(tag, props, ...children) {
    const e = Object.assign(document.createElement(tag), props);
    e.append(...children);
    return e;
  }

  function build() {
    host = document.createElement("yusr-find");
    host.style.cssText = "all: initial !important; position: fixed !important; top: 12px !important; inset-inline-end: 12px !important; z-index: 2147483647 !important;";
    const root = host.attachShadow({ mode: "closed" });
    const css = make("style", {
      textContent: `
        form { display: flex; align-items: center; gap: 8px; padding: 8px 10px; margin: 0; border-radius: 10px; font: 14px/1.4 system-ui, sans-serif;
          background: #fff; color: #1c1c1c; border: 1px solid #c9c9c9; box-shadow: 0 4px 18px #0003; max-width: calc(100vw - 24px); box-sizing: border-box; flex-wrap: wrap; }
        input[type="text"] { font: inherit; width: 200px; padding: 5px 8px; border: 1px solid #aaa; border-radius: 6px; background: #fff; color: inherit; }
        input:focus-visible, button:focus-visible { outline: 2px solid #1f6feb; outline-offset: 1px; }
        label { display: flex; align-items: center; gap: 4px; white-space: nowrap; }
        output { min-width: 70px; text-align: center; color: #555; }
        button { font: inherit; min-width: 30px; height: 30px; border: 0; border-radius: 6px; background: transparent; color: inherit; cursor: pointer; }
        button:hover { background: #0001; }
        @media (prefers-color-scheme: dark) {
          form { background: #242424; color: #eee; border-color: #555; }
          input[type="text"] { background: #161616; border-color: #666; }
          output { color: #bbb; }
          button:hover { background: #fff2; }
        }`,
    });
    box = make("input", { type: "text", dir: "auto", placeholder: say("words"), ariaLabel: say("words"), autocomplete: "off", spellcheck: false });
    label = make("output", {});
    whole = make("input", { type: "checkbox" });
    strict = make("input", { type: "checkbox" });
    const button = (key, sign, act) => {
      const b = make("button", { type: "button", title: say(key), ariaLabel: say(key), textContent: sign });
      b.addEventListener("click", act);
      return b;
    };
    const form = make(
      "form",
      { dir: say("@@bidi_dir") || "auto" },
      box,
      label,
      button("previous", "↑", () => move(-1)),
      button("next", "↓", () => move(1)),
      make("label", {}, whole, say("whole")),
      make("label", {}, strict, say("strict")),
      button("close", "×", close)
    );
    form.addEventListener("submit", (e) => e.preventDefault());
    box.addEventListener("input", () => {
      clearTimeout(timer);
      timer = setTimeout(search, 120);
    });
    for (const c of [whole, strict]) c.addEventListener("change", search);
    for (const kind of ["keydown", "keyup", "keypress"]) {
      host.addEventListener(kind, (e) => e.stopPropagation());
    }
    form.addEventListener("keydown", (e) => {
      if (e.isComposing) return;
      if (e.key === "Escape") close();
      else if (e.key === "Enter" && e.target === box) move(e.shiftKey ? -1 : 1);
      else return;
      e.preventDefault();
    });
    root.append(css, form);
  }

  globalThis.yusrOpen = () => {
    const picked = String(getSelection() ?? "").trim();
    if (!host) build();
    if (!host.isConnected) document.documentElement.append(host);
    if (picked && picked.length < 100 && !picked.includes("\n")) box.value = picked;
    box.focus();
    box.select();
    if (box.value) search();
  };
  globalThis.yusrOpen();
})();
