const api = globalThis.browser ?? globalThis.chrome;
let core;

function load() {
  core ??= fetch(api.runtime.getURL("yusr.wasm"))
    .then((r) => r.arrayBuffer())
    .then((b) => WebAssembly.instantiate(b))
    .then((w) => w.instance.exports)
    .catch((e) => {
      core = undefined;
      throw e;
    });
  return core;
}

async function find({ text, words, strict, whole }) {
  const yusr = await load();
  const give = (s) => {
    const bytes = new TextEncoder().encode(s);
    const at = yusr.take(bytes.length);
    new Uint8Array(yusr.memory.buffer, at, bytes.length).set(bytes);
    return [at, bytes.length];
  };
  const answer = yusr.find(...give(text), ...give(words), strict ? 1 : 0, whole ? 1 : 0);
  const [count] = new Uint32Array(yusr.memory.buffer, answer, 1);
  const places = Array.from(new Uint32Array(yusr.memory.buffer, answer + 4, count));
  yusr.done(answer);
  return places;
}

api.runtime.onMessage.addListener((message, sender, reply) => {
  if (sender.id !== api.runtime.id || message?.kind !== "find") return false;
  find(message).then(
    (places) => reply({ places }),
    () => {
      core = undefined;
      reply({ failed: true });
    }
  );
  return true;
});

async function open(tab) {
  const target = { tabId: tab.id };
  try {
    await api.scripting.insertCSS({ target, files: ["page.css"] });
    await api.scripting.executeScript({ target, files: ["page.js"] });
  } catch {
    await api.action.setBadgeText({ tabId: tab.id, text: "×" });
  }
}

api.action.onClicked.addListener(open);
