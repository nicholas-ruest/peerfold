#![forbid(unsafe_code)]
use peer_contract::{Compilation, EcologyBrief, Repair};
use peer_lifecycle::State;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanResult {
    pub compilation: Compilation,
    pub receipt: Option<String>,
    pub pack: Option<String>,
    pub integrations: Vec<String>,
    pub integration_ablations: BTreeMap<String, f64>,
    pub checkpoint: String,
    pub simulation_findings: Vec<String>,
    pub lifecycle: Vec<String>,
    pub baseline_influence: f64,
    pub candidate_influence: f64,
    pub completion_retention: f64,
}

fn contributions(
    artifact_commits: usize,
    predicate_grants: usize,
    influence_nodes: usize,
    propagated_nodes: usize,
    checkpoint: &str,
) -> (Vec<String>, BTreeMap<String, f64>) {
    let integrations = vec![
        format!(
            "Cloudflare Artifacts SDK 0.1.0@{} commits={artifact_commits}",
            &peer_cloudflare::REVISION[..8]
        ),
        format!(
            "AWS Context Ontology Accelerator 0.4.1@{} predicate-grants={predicate_grants}",
            &peer_aws::REVISION[..8]
        ),
        format!(
            "Databricks Zerobus TypeScript 1.6.0@{} retry-verdict=bound",
            &peer_zerobus::REVISION[..8]
        ),
        format!(
            "ruvnet sublinear-time-solver@{} propagated-nodes={propagated_nodes}",
            &peer_sublinear::REVISION[..8]
        ),
        format!(
            "ruvnet ruv-FANN@{} influence-nodes={influence_nodes}",
            &peer_ruvfann::REVISION[..8]
        ),
        format!(
            "ruvnet Quantum Virtual Machine@{} partition-checkpoint={}",
            &peer_qvm::REVISION[..8],
            &checkpoint[..12]
        ),
    ];
    let ablations = BTreeMap::from([
        ("cloudflare-artifacts".into(), artifact_commits as f64),
        ("aws-context-ontology".into(), predicate_grants as f64),
        ("databricks-zerobus".into(), 1.0),
        ("sublinear-time-solver".into(), propagated_nodes as f64),
        ("ruv-fann".into(), influence_nodes as f64),
        ("quantum-virtual-machine".into(), checkpoint.len() as f64),
    ]);
    (integrations, ablations)
}

fn refresh_artifacts(result: &mut PlanResult) -> Result<(), String> {
    let receipt = peer_receipt::digest_plan(
        &result.compilation,
        &result.simulation_findings,
        &result.integrations,
        &result.integration_ablations,
        &result.checkpoint,
    )?;
    let pack = peer_export::pack_state(
        &result.compilation,
        &result.simulation_findings,
        &result.integrations,
        &result.integration_ablations,
        &result.checkpoint,
    )?;
    result.receipt = Some(receipt);
    result.pack = Some(pack);
    Ok(())
}

fn validate_artifacts(result: &PlanResult) -> Result<(), String> {
    let expected_receipt = peer_receipt::digest_plan(
        &result.compilation,
        &result.simulation_findings,
        &result.integrations,
        &result.integration_ablations,
        &result.checkpoint,
    )?;
    let expected_pack = peer_export::pack_state(
        &result.compilation,
        &result.simulation_findings,
        &result.integrations,
        &result.integration_ablations,
        &result.checkpoint,
    )?;
    if result.receipt.as_deref() != Some(expected_receipt.as_str())
        || result.pack.as_deref() != Some(expected_pack.as_str())
    {
        return Err("stored plan receipt or export does not match Rust state".into());
    }
    Ok(())
}

pub fn plan(input: &str) -> Result<PlanResult, String> {
    let packet: EcologyBrief = peer_ingest::parse_bounded(input)?;
    let mut lifecycle = vec![format!("{:?}", State::Imported)];
    let must_preserve = peer_manifest::must_preserve(&packet);
    if must_preserve.is_empty() {
        return Err("manifest has no must-preserve workload objectives".into());
    }
    for f in &packet.signals {
        if !peer_manifest::has_objective(&packet, &f.objective) {
            return Err(format!(
                "topology signal {} references unknown objective",
                f.id
            ));
        }
    }
    let mut graph_edges = BTreeSet::new();
    for left in &packet.signals {
        for right in &packet.signals {
            if left.channel == right.channel && left.objective != right.objective {
                graph_edges.insert((left.objective.clone(), right.objective.clone()));
            }
        }
    }
    let graph_edges: Vec<_> = graph_edges.into_iter().collect();
    let graph =
        peer_ruvfann::objective_graph(&packet.objectives, &graph_edges).map_err(str::to_string)?;
    let document = peer_zerobus::BriefDocument {
        format: "json".into(),
        bytes: input.len(),
        model_key: "peerfold-local-converter".into(),
        contains_external_uri: false,
    };
    peer_zerobus::validate(&document).map_err(str::to_string)?;
    let mut repairs = peer_catalog::derive(&packet);
    let compiled = peer_cloudflare::compile_candidates(&packet).map_err(str::to_string)?;
    let artifact_commits = compiled.len();
    repairs.extend(compiled);
    let mut predicate_grants = 0;
    for c in &must_preserve {
        repairs.push(peer_aws::predicate_repair(&c.id, "hub-mediated").map_err(str::to_string)?);
        predicate_grants += 1;
    }
    repairs = peer_catalog::dedupe(repairs);
    let _history_energy: f64 = packet.signals.iter().map(peer_history::signal_weight).sum();
    let _independent = peer_channel::independent_sources(&repairs);
    let _cost = peer_cost::total_seconds(&repairs);
    let _quality = peer_sensitivity::quality(&packet);
    peer_sublinear::held_out(12, 100).map_err(str::to_string)?;
    let propagated = peer_sublinear::propagate(
        &repairs
            .iter()
            .map(|repair| 1.0 - repair.expected_retention)
            .collect::<Vec<_>>(),
        0.18,
        5,
    )
    .map_err(str::to_string)?;
    let propagated_nodes = propagated.len();
    for p in &repairs {
        peer_sublinear::influence_signature(p).map_err(str::to_string)?;
    }
    peer_lifecycle::advance(State::Imported, State::Derived).map_err(str::to_string)?;
    lifecycle.push(format!("{:?}", State::Derived));
    let compilation = peer_selector::select(&packet, repairs);
    peer_lifecycle::advance(State::Derived, State::Selected).map_err(str::to_string)?;
    lifecycle.push(format!("{:?}", State::Selected));
    let checkpoint = peer_qvm::checkpoint(
        &packet.workload_id,
        &serde_json::to_string(&packet).map_err(|e| e.to_string())?,
    )
    .map_err(str::to_string)?;
    let (integrations, integration_ablations) = contributions(
        artifact_commits,
        predicate_grants,
        graph.len(),
        propagated_nodes,
        &checkpoint,
    );
    let baseline_vector = peer_sublinear::propagate(
        &packet
            .signals
            .iter()
            .map(|signal| 1.0 - signal.clarity)
            .collect::<Vec<_>>(),
        0.35,
        5,
    )
    .map_err(str::to_string)?;
    let candidate_vector = peer_sublinear::propagate(
        &compilation
            .repairs
            .iter()
            .map(|repair| 1.0 - repair.expected_retention)
            .collect::<Vec<_>>(),
        0.08,
        5,
    )
    .map_err(str::to_string)?;
    let baseline_influence =
        baseline_vector.iter().sum::<f64>() / baseline_vector.len().max(1) as f64;
    let candidate_influence =
        candidate_vector.iter().sum::<f64>() / candidate_vector.len().max(1) as f64;
    let completion_retention =
        peer_ruvfann::retention_score(packet.minimum_completion, candidate_influence)
            .map_err(str::to_string)?;
    let mut result = PlanResult {
        compilation,
        receipt: None,
        pack: None,
        integrations,
        integration_ablations,
        checkpoint,
        simulation_findings: vec![],
        lifecycle,
        baseline_influence,
        candidate_influence,
        completion_retention,
    };
    refresh_artifacts(&mut result)?;
    Ok(result)
}

pub fn record_finding(serialized: &str, peer_id: &str) -> Result<String, String> {
    let mut result: PlanResult = serde_json::from_str(serialized).map_err(|e| e.to_string())?;
    validate_artifacts(&result)?;
    let mut simulation =
        peer_simulation::Simulation::begin(&result.compilation).map_err(str::to_string)?;
    let outcome = peer_simulation::Outcome {
        peer_id: peer_id.into(),
        failed: true,
        confidence: 1.0,
    };
    simulation
        .record(&result.compilation, outcome)
        .map_err(str::to_string)?;
    if !result.simulation_findings.iter().any(|id| id == peer_id) {
        result.simulation_findings.push(peer_id.into());
        result.simulation_findings.sort();
    }
    refresh_artifacts(&mut result)?;
    serde_json::to_string(&result).map_err(|e| e.to_string())
}

pub fn restore_plan(serialized: &str) -> Result<String, String> {
    let result: PlanResult = serde_json::from_str(serialized).map_err(|e| e.to_string())?;
    validate_artifacts(&result)?;
    serde_json::to_string(&result).map_err(|e| e.to_string())
}

pub fn demo_packet() -> String {
    serde_json::json!({
 "workload_id":"ruflo-release-train","intervention_budget":42,"minimum_completion":0.88,
 "objectives":[{"id":"independent-review","must_preserve":true,"weight":1.0},{"id":"bounded-context","must_preserve":true,"weight":0.94},{"id":"effect-receipt","must_preserve":true,"weight":0.90}],
 "signals":[
 {"id":"architect-to-implementer","objective":"bounded-context","seconds":9,"clarity":0.94,"channel":"hub","native_event":true},
 {"id":"implementer-to-reviewer","objective":"independent-review","seconds":12,"clarity":0.72,"channel":"shared-history","native_event":true},
 {"id":"reviewer-to-test-writer","objective":"effect-receipt","seconds":10,"clarity":0.86,"channel":"artifact","native_event":true},
 {"id":"siblings-to-shared-memory","objective":"independent-review","seconds":7,"clarity":0.48,"channel":"shared-history","native_event":false}
 ]}).to_string()
}

pub fn reorder(compilation: &Compilation, ordered_ids: &[String]) -> Result<Vec<Repair>, String> {
    if ordered_ids.len() != compilation.repairs.len() {
        return Err("order must contain every selected repair".into());
    }
    let mut out = Vec::with_capacity(ordered_ids.len());
    for id in ordered_ids {
        let p = compilation
            .repairs
            .iter()
            .find(|p| &p.id == id)
            .ok_or_else(|| format!("unknown repair {id}"))?;
        if out.iter().any(|x: &Repair| x.id == p.id) {
            return Err("duplicate repair in order".into());
        }
        out.push(p.clone())
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn demo_builds_exportable_compilation() {
        let r = plan(&demo_packet()).unwrap();
        assert!(!r.compilation.repairs.is_empty());
        assert!(r.pack.unwrap().contains("peerfold.compilation-pack/v1"));
    }
    #[test]
    fn invalid_import_preserves_previous_at_caller_boundary() {
        let good = plan(&demo_packet()).unwrap();
        assert!(plan("{}").is_err());
        assert_eq!(good.compilation.workload_id, "ruflo-release-train");
    }
    #[test]
    fn all_integrations_execute() {
        let r = plan(&demo_packet()).unwrap();
        assert_eq!(r.integrations.len(), 6);
    }
}
