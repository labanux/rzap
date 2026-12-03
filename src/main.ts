import { invoke } from "@tauri-apps/api/core";

interface Plugin { name: string; file: string; package: string; present: boolean }
interface Diagnostics {
  app_version: string;
  webkit_version: string;
  user_agent: string;
  os: string;
  session_type: string;
  desktop: string;
  gpu_vendors: string[];
  dmabuf_renderer_disabled: boolean;
  spellcheck_languages: string[];
  data_dir: string;
  plugins: Plugin[];
  missing_packages: string[];
}

const el = <T extends HTMLElement>(sel: string) => document.querySelector(sel) as T;

function row(label: string, value: string, cls = ""): HTMLTableRowElement {
  const tr = document.createElement("tr");
  const a = document.createElement("td");
  a.textContent = label;
  const b = document.createElement("td");
  const code = document.createElement("code");
  code.textContent = value;
  if (cls) code.className = cls;
  b.append(code);
  tr.append(a, b);
  return tr;
}

function asText(d: Diagnostics): string {
  const lines = [
    `RZap ${d.app_version}`,
    `WebKitGTK: ${d.webkit_version}`,
    `OS: ${d.os}`,
    `Session: ${d.session_type} / ${d.desktop}`,
    `GPU: ${d.gpu_vendors.join(", ") || "unknown"}`,
    `DMABUF renderer disabled: ${d.dmabuf_renderer_disabled}`,
    `Spell-check: ${d.spellcheck_languages.join(", ")}`,
    `User agent: ${d.user_agent}`,
    "GStreamer plugins:",
    ...d.plugins.map((p) => `  ${p.present ? "OK     " : "MISSING"} ${p.name} (${p.package})`),
  ];
  return lines.join("\n");
}

async function render() {
  const d = await invoke<Diagnostics>("diagnostics");

  const warnings = el<HTMLElement>("#warnings");
  warnings.replaceChildren();
  if (d.missing_packages.length) {
    const w = document.createElement("div");
    w.className = "warn";
    w.innerHTML = "<strong>Some media features may not work.</strong> Install the missing packages:<br>";
    const c = document.createElement("code");
    c.textContent = `sudo apt install ${d.missing_packages.join(" ")}`;
    w.append(c);
    warnings.append(w);
  }

  const facts = el<HTMLTableElement>("#facts").tBodies[0];
  facts.replaceChildren(
    row("RZap version", d.app_version),
    row("WebKitGTK", d.webkit_version),
    row("OS", d.os),
    row("Session / desktop", `${d.session_type} / ${d.desktop}`),
    row("GPU vendor(s)", d.gpu_vendors.join(", ") || "unknown"),
    row("DMABUF renderer disabled", String(d.dmabuf_renderer_disabled)),
    row("Spell-check languages", d.spellcheck_languages.join(", ")),
    row("User agent", d.user_agent),
    row("Data directory", d.data_dir),
  );

  const plugins = el<HTMLTableElement>("#plugins").tBodies[0];
  plugins.replaceChildren(
    ...d.plugins.map((p) => row(`${p.name} (${p.package})`, p.present ? "present" : "missing", p.present ? "ok" : "bad")),
  );

  el<HTMLButtonElement>("#copy").onclick = () => navigator.clipboard.writeText(asText(d));
}

el<HTMLButtonElement>("#refresh").addEventListener("click", render);
render().catch((e) => {
  el<HTMLElement>("#warnings").textContent = `Failed to load diagnostics: ${e}`;
});
