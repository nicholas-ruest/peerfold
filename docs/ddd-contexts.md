# PeerFold bounded-context map

| # | Context / ubiquitous language | Aggregate root | Invariants | Events | Port | Code / tests |
|---|---|---|---|---|---|---|
| 1 | Brief Intake: packet, manifest, accepted revision | `BriefIntake` | known fields; bounded budget/threshold; accepted revision only mutates after validation | `IntakeEvent` | `IntakeRepository` | `peer-contract`; invalid budget preserves state |
| 2 | Interaction Memory: native event, authored signal, channel, coverage | `EdgeSignalMemory` | unique signal identity; native/authored partition retained | `HistoryEvent` | `HistoryPort` | `peer-history`; duplicate cannot overwrite |
| 3 | Repair Catalog: candidate repair, source, identity | `RepairCatalog` | same identity cannot name conflicting objective | `CatalogEvent` | `CatalogPort` | `peer-catalog`; conflict rejected |
| 4 | Objective Graph: must_preserve objective, dependency, epoch | `ObjectiveMap` | closed nodes; no dangling edge; positive epoch | `GraphEvent` | `GraphPort` | `peer-ruvfann`; dangling/zero epoch rejected |
| 5 | Intervention Economics: quote, reservation, hard budget | `CompilationBudget` | reservation never exceeds limit; failed reservation is atomic | `BudgetEvent` | `CostPort` | `peer-cost`; preserved remainder test |
| 6 | Ecology Sensitivity: retention, uncovered share, abstention | `SensitivityMap` | values require quality ≥0.35; uncovered share retained | `SensitivityEvent` | `SensitivityPort` | `peer-sensitivity`; weak evidence abstains |
| 7 | Topology Compilation: compiled order, repair identity, revision | `TestCompilation` | no abstained compile; order is a complete permutation | `CompilationEvent` | `CompilationRepository` | `peer-selector`; forged reorder atomicity |
| 8 | Sandbox Simulation: finding, outcome, closed run | `Simulation` | outcome belongs to compilation; closed run immutable | `SimulationEvent` | `SimulationPort` | `peer-simulation`; foreign outcome rejected |
| 9 | Receipt Ledger: immutable manifest receipt, duplicate, conflict | `ReceiptLedger` | one digest per manifest; conflict never overwrites | `ReceiptEvent` | `ReceiptPort` | `peer-receipt`; conflict preservation test |
| 10 | Pack Export: versioned pack, eligibility, MIME | `ExportPack` | abstention cannot export; receipt is 64 hex bytes | `ExportEvent` | `ExportPort` | `peer-export`; blocked and verified paths |

## Context relationships

`Brief Intake → Interaction Memory / Objective Graph → Repair Catalog → Intervention Economics + Ecology Sensitivity → Topology Compilation → Sandbox Simulation → Receipt Ledger → Pack Export`.

Integration crates are anti-corruption layers: Cloudflare Artifacts versions accepted topology candidates; AWS COA supplies grant-controlled intervention predicates; Databricks Zerobus preserves retry ambiguity; sublinear-time-solver propagates bounded influence; ruv-FANN scores retention on a closed graph; Quantum Virtual Machine binds buffer partitions. The `peer-app` crate is the application service and does not own domain rules.
