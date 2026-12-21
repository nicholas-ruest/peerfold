import init, {
  demo_packet,
  plan_compilation,
  record_finding,
  restore_plan,
} from "../pkg/peer_wasm.js";
import { percent, seconds, shortReceipt } from "./presentation";
import "./style.css";

type Repair = {
  id: string;
  objective: string;
  seconds: number;
  expected_retention: number;
  channel: string;
  source: string;
};

type Result = {
  compilation: {
    workload_id: string;
    repairs: Repair[];
    seconds: number;
    uncovered_share: number;
    verdict: "ReadyToExport" | "Abstain";
    reasons: string[];
  };
  receipt: string | null;
  pack: string | null;
  integrations: string[];
  integration_ablations: Record<string, number>;
  checkpoint: string;
  simulation_findings: string[];
  lifecycle: string[];
  baseline_influence: number;
  candidate_influence: number;
  completion_retention: number;
};

type Brief = {
  workload_id: string;
  intervention_budget: number;
  minimum_completion: number;
  objectives: Array<{ id: string; must_preserve: boolean; weight: number }>;
  signals: unknown[];
};

document.querySelector<HTMLDivElement>("#app")!.innerHTML = `
<header>
  <a class="brand" href="#top" aria-label="PeerFold home"><span>◒</span> PeerFold</a>
  <div class="local">LOCAL-FIRST · RUST/WASM</div>
</header>
<main id="top">
  <section class="hero">
    <div>
      <p class="eyebrow">Agent-team topology, before live tools</p>
      <h1>Fold a noisy swarm into <em>a testable plan.</em></h1>
      <p class="lede">Turn an agent workload into the smallest receipt-bound communication and memory change that preserves completion in paired counterfactuals.</p>
      <div class="hero-actions">
        <button id="load" class="primary">Compile the example</button>
        <a href="#planner">Bring an ecology manifest ↓</a>
      </div>
    </div>
    <div class="peer-orbit" aria-label="Animated topology compilation preview">
      <div class="floor"></div><i class="tower one"></i><i class="tower two"></i>
      <span class="beam beam-a"></span><span class="beam beam-b"></span>
      <b>AGENT</b><b>EDGE</b><strong>FOLD</strong>
    </div>
  </section>
  <section class="steps" aria-label="Topology workflow">
    <span class="active">01 Describe the ecology</span><span>02 Compare matched folds</span><span>03 Simulate & export</span>
  </section>
  <section id="planner" class="planner">
    <aside class="input">
      <div class="section-head"><div><small>ECOLOGY MANIFEST</small><h2>What must the agent team preserve?</h2></div><span class="private">Never uploaded</span></div>
      <label for="packet">Bounded JSON · 128 KB max</label>
      <textarea id="packet" spellcheck="false"></textarea>
      <label for="budget">Intervention budget <output id="budgetOut">42s</output></label>
      <input id="budget" type="range" min="5" max="120" value="42">
      <div class="actions"><button id="mint" class="primary">Compile peer fold <span>→</span></button><button id="invalid">Try hostile import</button></div>
      <p id="error" role="alert" hidden></p>
    </aside>
    <section class="result" aria-live="polite">
      <div id="empty"><div class="empty-mark">◒</div><h2>Your topology fold appears here</h2><p>A rejected manifest never replaces the last accepted compilation.</p></div>
      <div id="ready" hidden>
        <div class="section-head"><div><small>COMPILED TOPOLOGY</small><h2 id="manifest"></h2></div><span id="verdict" class="pill"></span></div>
        <div class="metrics"><div><b id="influence"></b><span>residual influence</span></div><div><b id="retention"></b><span>completion retention</span></div><div><b id="repairCount"></b><span>selected changes</span></div></div>
        <div id="peerView" class="peer-view" aria-label="Interactive agent ecology fold"><div class="horizon"></div><div id="topologyObjects"></div><p id="topologyCaption">Choose an intervention to inspect its edge role.</p></div>
        <div id="runway" class="runway" role="list" aria-label="Compiled topology interventions"></div>
        <div class="receipt"><div><small>TOPOLOGY RECEIPT</small><code id="receipt"></code></div><button id="download">Export topology pack</button></div>
      </div>
    </section>
  </section>
  <section class="mechanism">
    <p class="eyebrow">The mechanism</p><h2>Paired ecology evidence.<br><em>One exportable fold.</em></h2>
    <div class="cards"><article><b>01</b><h3>Version the state</h3><p>Cloudflare Artifacts semantics bind each accepted topology to a content-addressed commit.</p></article><article><b>02</b><h3>Propagate influence</h3><p>Rust applies bounded Neumann propagation and a Ruv-FANN retention score across declared channels.</p></article><article><b>03</b><h3>Choose the minimum</h3><p>A MANTA-inspired structural repair frontier selects changes under a hard intervention budget and preserves abstention.</p></article></div>
  </section>
</main>
<footer><span>MIT · 2026 Nicholas Ruest</span><span>Authored mechanism evidence, not proof of production agent safety.</span></footer>`;

const packet = document.querySelector<HTMLTextAreaElement>("#packet")!;
const budget = document.querySelector<HTMLInputElement>("#budget")!;
const error = document.querySelector<HTMLParagraphElement>("#error")!;
let current: Result | null = null;

function safe(value: string): string {
  const node = document.createElement("span");
  node.textContent = value;
  return node.innerHTML;
}

function applyBudget(): string {
  const parsed = JSON.parse(packet.value) as Brief;
  parsed.intervention_budget = Number(budget.value);
  return JSON.stringify(parsed);
}

function focusRepair(repair: Repair, index: number): void {
  document.querySelector("#topologyCaption")!.textContent = `${repair.objective} · ${seconds(repair.seconds)} · ${percent(repair.expected_retention)} expected retention`;
  document.querySelector("#topologyObjects")!.innerHTML = `<i class="topology-cube cube-${index % 3}"></i><i class="topology-ring"></i><span>${safe(repair.channel)}</span>`;
  document.querySelectorAll<HTMLButtonElement>(".repair-card").forEach((button) => button.setAttribute("aria-pressed", String(button.dataset.repair === repair.id)));
}

function render(result: Result): void {
  current = result;
  document.querySelector<HTMLElement>("#empty")!.hidden = true;
  document.querySelector<HTMLElement>("#ready")!.hidden = false;
  document.querySelector("#manifest")!.textContent = result.compilation.workload_id;
  document.querySelector("#verdict")!.textContent = result.compilation.verdict === "ReadyToExport" ? "READY TO SIMULATE" : "ABSTAIN";
  document.querySelector("#influence")!.textContent = percent(result.candidate_influence);
  document.querySelector("#retention")!.textContent = percent(result.completion_retention);
  document.querySelector("#repairCount")!.textContent = String(result.compilation.repairs.length);
  document.querySelector("#receipt")!.textContent = result.receipt ? shortReceipt(result.receipt) : "abstained";
  document.querySelector("#runway")!.innerHTML = result.compilation.repairs.map((repair, index) => {
    const marked = result.simulation_findings.includes(repair.id);
    return `<article role="listitem"><button class="repair-card" data-repair="${safe(repair.id)}" aria-pressed="false"><span class="ordinal">${String(index + 1).padStart(2, "0")}</span><span><small>${safe(repair.objective)}</small><strong>${safe(repair.id)}</strong><em>${seconds(repair.seconds)} · ${percent(repair.expected_retention)} retention</em></span></button><button class="rehearse" data-finding="${safe(repair.id)}" aria-pressed="${String(marked)}">${marked ? "Probe recorded" : "Run probe"}</button></article>`;
  }).join("");
  document.querySelectorAll<HTMLButtonElement>(".repair-card").forEach((button, index) => button.addEventListener("click", () => focusRepair(result.compilation.repairs[index]!, index)));
  document.querySelectorAll<HTMLButtonElement>(".rehearse").forEach((button) => button.addEventListener("click", () => {
    if (!current) return;
    try {
      render(JSON.parse(record_finding(JSON.stringify(current), button.dataset.finding ?? "")) as Result);
    } catch (reason) {
      error.textContent = String(reason);
      error.hidden = false;
    }
  }));
  if (result.compilation.repairs[0]) focusRepair(result.compilation.repairs[0], 0);
  localStorage.setItem("peerfold:last-accepted", JSON.stringify(result));
}

function compile(source?: string): void {
  error.hidden = true;
  try {
    render(JSON.parse(plan_compilation(source ?? applyBudget())) as Result);
  } catch (reason) {
    error.textContent = String(reason);
    error.hidden = false;
  }
}

document.querySelector("#load")!.addEventListener("click", () => {
  packet.value = demo_packet(); budget.value = "42"; compile(packet.value);
  document.querySelector("#planner")!.scrollIntoView({ behavior: "smooth" });
});
document.querySelector("#mint")!.addEventListener("click", () => compile());
document.querySelector("#invalid")!.addEventListener("click", () => compile('{"workload_id":"forged","raw_asset":"https://example.invalid"}'));
budget.addEventListener("input", () => { document.querySelector("#budgetOut")!.textContent = seconds(Number(budget.value)); });
document.querySelector("#download")!.addEventListener("click", () => {
  if (!current?.pack) return;
  const blob = new Blob([current.pack], { type: "application/json" });
  const anchor = document.createElement("a"); anchor.href = URL.createObjectURL(blob);
  anchor.download = `peerfold-${current.compilation.workload_id}.json`; anchor.click(); URL.revokeObjectURL(anchor.href);
});

await init();
packet.value = demo_packet();
const restored = localStorage.getItem("peerfold:last-accepted");
if (restored) {
  try { render(JSON.parse(restore_plan(restored)) as Result); }
  catch { localStorage.removeItem("peerfold:last-accepted"); }
}
