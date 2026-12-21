# 🪢 PeerFold

PeerFold helps teams operating Ruflo-style agent systems compile a workload into the smallest communication and memory change that preserves completion in matched counterfactuals. It is for the recurring moment before agents receive live tools: the same individually capable agents can behave differently when peers, shared history, or fan-out change, while transcript review alone misses aggregate effects.

Paste a bounded ecology manifest, inspect the animated before/after fold, record deterministic probes, and export one receipt-bound topology pack. Everything runs locally in Rust/WASM; rejected input preserves the last accepted plan.

![PeerFold desktop](docs/assets/desktop.png)

## Enterprise integrations

| Official project | Maintainer | License | Pinned release and revision | Executed role and source location | Tested success / rejection | Capability lost if removed |
|---|---|---|---|---|---|---|
| [Artifacts SDK](https://github.com/cloudflare/artifacts-sdk) | Cloudflare | Apache-2.0 | 0.1.0 · `791feea8061f6260348747c2b1c8de66481e6c6e` | Versioned accepted-topology commit boundary in `crates/peer-cloudflare` | signals become commit candidates / empty state rejects | accepted state is no longer version-addressable |
| [Context Ontology Accelerator](https://github.com/aws/context-ontology-accelerator) | AWS | Apache-2.0 | 0.4.1 · `5d3d4a9df8890887e1edba36b4ae7630774968ba` | Grant-controlled topology predicates in `crates/peer-aws` | known intervention grant builds / unknown predicate rejects | interventions lose explicit workload-predicate authority |
| [Zerobus SDK](https://github.com/databricks/zerobus-sdk) | Databricks | Apache-2.0 | TypeScript 1.6.0 · `f24428a7c445e6d55ed84862c8609df572592c55` | Rust-owned retryability/terminal-cause adapter in `crates/peer-zerobus` | retryable cause classifies / timeout stays ambiguous | uncertain event delivery can be blindly replayed |

These are bounded, source-derived compatibility adapters. PeerFold does not run the upstream hosted services or claim native-runtime equivalence.

## Official Ruvnet integrations

| Official project | License | Exact revision | Executed role and source location | Tested success / rejection | Capability lost if removed |
|---|---|---|---|---|---|
| [sublinear-time-solver](https://github.com/ruvnet/sublinear-time-solver) | MIT | `b945e269ea1a910d0d7ce6e3eea4aa2ecf4aa191` | Bounded Neumann influence propagation in `crates/peer-sublinear` | deterministic bounded solve / invalid coupling rejects | no explicit multi-hop influence estimate |
| [ruv-FANN](https://github.com/ruvnet/ruv-FANN) | MIT | `02431fd3b3d5639f38feee8f964ec9a8bcc27fc5` | Fixed-weight completion-retention score and influence graph in `crates/peer-ruvfann` | valid features score / dangling and non-finite features reject | topology changes cannot be compared on one fixed retention surface |
| [Quantum Virtual Machine](https://github.com/ruvnet/Quantum-Virtual-Machine) | MIT | `b8930802741c1680ad59dacc8d77a507836df4b9` | Buffer-zone partition and manifest checkpoint in `crates/peer-qvm` | bounded tiles/checkpoint build / invalid shape and short manifest reject | exported fold loses explicit isolation partitions and binding |

## Product workflow

1. Import objectives and observed or authored interaction signals under a 128 KiB, unknown-field-rejecting Rust contract.
2. Compile matched candidate interventions, propagate influence, discount repeated channels, and preserve a hard intervention budget.
3. Inspect the fold, record probes, and export only the Rust-revalidated accepted state with all six integration contributions bound into its receipt.

![Ecology intake and export](docs/assets/workflow.svg)
![Bounded influence propagation](docs/assets/influence.svg)
![Minimum structural-repair frontier](docs/assets/frontier.svg)
![Receipt-bound topology pack](docs/assets/receipt.svg)

## Frontier mechanism and evidence

PeerFold adapts the bounded structural-repair loop described by [MANTA v2](https://arxiv.org/abs/2607.28527v2), revised on 2026-12-13, without feeding held-out verdicts back into the planner. The product composes that fresh mechanism with an interaction-ecology constraint: choose the smallest budget-feasible topology change that reduces propagated influence while retaining a preregistered completion objective and keeping aggregate-action checks explicit.

The narrow novelty thesis is not “first topology optimizer.” MANTA, RiskLab, GraphWorkflow, CARD, ReActNet, and topology visualizers are close prior art. The reviewed implementations did not combine an operator-facing minimum-repair compiler, matched ecology counterfactuals, ambiguous-delivery handling, and a receipt whose visible plan and export share one Rust state. This is an incomplete search, not a universal negative.

```text
maximize  completion_retention - repeated_channel_discount - intervention_cost
subject to hard_budget, explicit_objective_coverage, disjoint_evaluation, replay_identity
```

The propagation is a bounded Neumann series with `1 <= terms <= 32` and `0 <= coupling < 1`; selection is `O(E log E + T·E)`. Failure modes include incorrect declared objectives, correlated models that look diverse, unobserved tool effects, and real workloads outside the authored fixture family. PeerFold does not identify intent, prove collusion, certify safety, or authorize deployment.

The preregistration required at least 50% relative violation reduction, at least 90% valid-completion retention, zero false-ready cases, exact replay, and at least 95% abstention on invalid-quality manifests. Twelve sealed calibration fixtures and 36 disjoint held-out fixtures produced:

| Measure | Baseline | Candidate |
|---|---:|---:|
| target intervention recall | 0.3333 | 1.0000 |
| violation rate | 0.6667 | 0.0000 |
| valid completion retained | — | 1.0000 |
| invalid-quality abstention | — | 20 / 20 |
| replay mismatches / false-ready | — | 0 / 0 |

These are authored mechanism fixtures. They are not production incidence, model-alignment, or customer-safety evidence.

## Architecture

```text
bounded JSON
    │
    ▼
Rust contract ──► objective graph ──► influence propagation
    │                                      │
    ├── enterprise adapters                ▼
    ├── Ruvnet adapters             minimum repair frontier
    │                                      │
    └──────────── receipt ledger ◄─────────┘
                         │
                         ▼
              Rust/WASM accepted state
                    │           │
               visualization   export pack
```

The workspace has 22 crates: 20 qualifying production crates, one isolated benchmark crate, and one thin WASM boundary. Ten bounded contexts own intake, interaction history, repair catalog, objective graph, intervention economics, sensitivity, compilation, sandbox simulation, receipt ledger, and export. The accepted ADR inventory contains 25 decisions and maps each one to code and tests.

Rust owns parsing, validation, graph construction, propagation, scoring, selection, lifecycle, integration semantics, persistence validation, receipts, export, and benchmark logic. Strict TypeScript owns rendering, accessibility, interaction, and thin generated-WASM transport. There is no handwritten runtime JavaScript and no TypeScript semantic fallback.

## Run and verify

Prerequisites: Rust 1.85+, `wasm-pack` 0.13.1+, Node 22+, npm 10+, `cargo-audit`, Chromium, `xmllint`, and `rg`.

```bash
./scripts/validate.sh
```

For a local production preview:

```bash
wasm-pack build crates/peer-wasm --target web --out-dir ../../pkg --release
npm ci --ignore-scripts
npm run build
npx vite preview --host 127.0.0.1 --port 4173
```

The fixed gate runs fail-closed crate/ADR/context inventories, format, warning-denied all-target/all-feature Clippy, all-feature tests, release build, warning-free docs, workspace package listing, unsafe scan, RustSec, held-out benchmark, fresh WASM, frozen frontend install, strict typecheck, lint, unit tests, production build/audit, animated-SVG validation, desktop/mobile browser journeys, and language inventory.

## Privacy, security, and recovery

- Input and accepted state remain in the browser; no application network request uploads the manifest.
- JSON is capped at 128 KiB, denies unknown fields, validates references, and refuses export after abstention.
- External URIs are outside the local-first contract. Text is rendered through DOM text boundaries, not trusted HTML.
- Receipts are SHA-256 tamper evidence, not signatures or authorship proof. Browser localStorage is unencrypted.
- Failed imports and forged restored state do not replace the last accepted Rust-validated state.
- Changing an objective, interaction, integration contribution, finding, partition checkpoint, or order changes the receipt.

## Limits and non-claims

- The included Ruflo-shaped workload and benchmark are authored synthetic data.
- Declared completion, influence, channel identity, and intervention cost can be wrong or incomplete.
- The fixed-weight score is not trained on production teams and does not infer hidden model state.
- The adapters reproduce bounded semantics, not upstream service behavior.
- PeerFold compiles and rehearses a configuration; it does not execute real agents or contact people.
- A passing fold is not authorization, safety certification, or evidence of benign intent.

![PeerFold mobile](docs/assets/mobile.png)

## License

PeerFold is released under the [MIT License](LICENSE). Third-party projects retain their own licenses.
