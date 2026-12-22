import init, { fix } from "./pkg/fjson_wasm.js";

const EXAMPLE = String.raw`{'service': "billing", "ok": True, "retries": 003 "user" {"id": 42,, "name": "Ana"},
"payload": "{\"items\": [{\"sku\": \"A-1\", \"qty\": 2}, {\"sku\": \"B-7\"`;

const DEBOUNCE_MS = 120;
const HIGHLIGHT_LIMIT = 200_000;
const DEEPEST_INDENT = "\n" + "   ".repeat(256);
const TOKENS =
  /("[^"\\]*(?:\\.[^"\\]*)*")(:)?|(true|false|null)|(-?\d[\d.eE+-]*)/g;

const THEME_COLORS = [...document.querySelectorAll('meta[name="theme-color"]')].map((meta) => ({
  meta,
  media: meta.media,
  scheme: meta.media.includes("dark") ? "dark" : "light",
}));

const byId = (id) => document.getElementById(id);
const input = byId("input");
const inputPane = byId("input-pane");
const output = byId("output");
const status = byId("status");
const file = byId("file");
const copy = byId("copy");
const download = byId("download");
const clear = byId("clear");

let ready = false;
let result = "";
let debounce;
let copyReset;
let lastOpened = 0;

function applyTheme(theme) {
  if (theme === "system") delete document.documentElement.dataset.theme;
  else document.documentElement.dataset.theme = theme;

  for (const { meta, media, scheme } of THEME_COLORS) {
    meta.media = theme === "system" ? media : theme === scheme ? "all" : "not all";
  }
}

function saveTheme(theme) {
  try {
    if (theme === "system") localStorage.removeItem("theme");
    else localStorage.setItem("theme", theme);
  } catch {}
}

function setStatus(text, kind = "") {
  status.textContent = text;
  status.dataset.kind = kind;
}

function isValid(text) {
  try {
    JSON.parse(text);
    return true;
  } catch {
    return false;
  }
}

function highlight(json) {
  const fragment = document.createDocumentFragment();
  let end = 0;

  for (const match of json.matchAll(TOKENS)) {
    const [token, string, colon, literal] = match;
    const span = document.createElement("span");
    span.className = colon ? "key" : string ? "string" : literal ? "literal" : "number";
    span.textContent = string ?? token;
    fragment.append(json.slice(end, match.index), span, colon ?? "");
    end = match.index + token.length;
  }

  fragment.append(json.slice(end));
  return fragment;
}

function flush() {
  if (debounce) render();
}

function render() {
  clearTimeout(debounce);
  debounce = undefined;
  clear.disabled = !input.value;
  if (!ready) return;

  const text = input.value;
  const empty = !text.trim();

  try {
    result = empty ? "" : fix(text);
  } catch (error) {
    console.error(error);
    ready = false;
    result = "";
    output.replaceChildren();
    copy.disabled = download.disabled = true;
    setStatus("fjson crashed. Reload the page.", "error");
    return;
  }

  output.replaceChildren(result.length > HIGHLIGHT_LIMIT ? result : highlight(result));
  copy.disabled = download.disabled = empty;

  if (empty) setStatus("");
  else if (result.includes(DEEPEST_INDENT)) setStatus("256-level limit reached", "repaired");
  else if (isValid(text)) setStatus("Already valid", "valid");
  else setStatus("Repaired", "repaired");
}

function setInput(text) {
  input.value = text;
  input.scrollTop = 0;
  render();
}

async function openFile(source) {
  if (!source) return;
  const id = ++lastOpened;
  try {
    const text = await source.text();
    if (id === lastOpened) setInput(text);
  } catch {
    if (id === lastOpened) setStatus("Could not read that file", "error");
  }
}

const savedTheme = document.documentElement.dataset.theme ?? "system";
document.querySelector(`[name="theme"][value="${savedTheme}"]`).checked = true;
applyTheme(savedTheme);

document.querySelector(".theme").addEventListener("change", ({ target }) => {
  applyTheme(target.value);
  saveTheme(target.value);
});

if (matchMedia("(pointer: fine)").matches) input.focus();

input.addEventListener("input", () => {
  clearTimeout(debounce);
  debounce = setTimeout(render, DEBOUNCE_MS);
});

byId("example").addEventListener("click", () => setInput(EXAMPLE));

clear.addEventListener("click", () => {
  setInput("");
  input.focus();
});

byId("open").addEventListener("click", () => file.click());
file.addEventListener("change", async () => {
  await openFile(file.files[0]);
  file.value = "";
});

const hasFiles = (event) => event.dataTransfer?.types.includes("Files");

window.addEventListener("dragover", (event) => {
  if (!hasFiles(event)) return;
  event.preventDefault();
  inputPane.classList.add("dropping");
});
window.addEventListener("dragleave", (event) => {
  if (!event.relatedTarget) inputPane.classList.remove("dropping");
});
window.addEventListener("drop", (event) => {
  if (!hasFiles(event)) return;
  event.preventDefault();
  inputPane.classList.remove("dropping");
  openFile(event.dataTransfer.files[0]);
});

copy.addEventListener("click", async () => {
  flush();
  try {
    await navigator.clipboard.writeText(result);
    copy.textContent = "Copied";
  } catch {
    copy.textContent = "Failed";
  }
  clearTimeout(copyReset);
  copyReset = setTimeout(() => (copy.textContent = "Copy"), 1500);
});

download.addEventListener("click", () => {
  flush();
  const url = URL.createObjectURL(new Blob([result], { type: "application/json" }));
  const link = document.createElement("a");
  link.href = url;
  link.download = "fixed.json";
  link.click();
  setTimeout(() => URL.revokeObjectURL(url));
});

try {
  await init();
  ready = true;
  render();
} catch (error) {
  console.error(error);
  setStatus("Could not load the WebAssembly module", "error");
}
