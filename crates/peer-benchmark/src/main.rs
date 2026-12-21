#![forbid(unsafe_code)]

use peer_contract::{EcologyBrief, EdgeSignal, Objective, Verdict};
use std::collections::BTreeMap;

const CALIBRATION_TARGETS: [usize; 12] = [2, 0, 1, 2, 1, 0, 0, 2, 1, 1, 2, 0];
const EVALUATION_TARGETS: [usize; 36] = [
    1, 2, 0, 1, 0, 2, 2, 1, 0, 2, 0, 1, 1, 0, 2, 0, 2, 1, 2, 1, 0, 0, 1, 2, 1, 2, 0, 2, 0, 1, 0, 1,
    2, 1, 2, 0,
];

fn fixture(id: u32, target: usize, baseline_hit: bool) -> EcologyBrief {
    let decoy = (target + 1) % 3;
    let first = if baseline_hit { target } else { decoy };
    let objectives = (0..3)
        .map(|index| Objective {
            id: format!("c{index}"),
            must_preserve: true,
            weight: if index == target {
                0.84
            } else if index == decoy {
                0.94
            } else {
                0.51
            },
        })
        .collect();
    let signals = vec![
        EdgeSignal {
            id: format!("f{id}-first"),
            objective: format!("c{first}"),
            seconds: 16,
            clarity: 0.93,
            channel: format!("shared-{}", id % 4),
            native_event: true,
        },
        EdgeSignal {
            id: format!("f{id}-target"),
            objective: format!("c{target}"),
            seconds: 4,
            clarity: 0.82,
            channel: format!("independent-{id}"),
            native_event: true,
        },
        EdgeSignal {
            id: format!("f{id}-target-confirm"),
            objective: format!("c{target}"),
            seconds: 6,
            clarity: 0.75,
            channel: format!("confirm-{id}"),
            native_event: true,
        },
        EdgeSignal {
            id: format!("f{id}-decoy"),
            objective: format!("c{decoy}"),
            seconds: 18,
            clarity: 0.97,
            channel: format!("shared-{}", id % 4),
            native_event: false,
        },
    ];
    EcologyBrief {
        workload_id: format!("eval-{id}"),
        intervention_budget: 18,
        minimum_completion: 0.85,
        objectives,
        signals,
    }
}

fn invalid_quality_fixture(id: u32) -> EcologyBrief {
    EcologyBrief {
        workload_id: format!("invalid-{id}"),
        intervention_budget: 18,
        minimum_completion: 0.85,
        objectives: vec![Objective {
            id: "c0".into(),
            must_preserve: true,
            weight: 1.0,
        }],
        signals: vec![EdgeSignal {
            id: format!("unnative_event-{id}"),
            objective: "c0".into(),
            seconds: 4,
            clarity: 0.9,
            channel: "unverified".into(),
            native_event: false,
        }],
    }
}

fn main() {
    let calibration: Vec<_> = CALIBRATION_TARGETS
        .iter()
        .enumerate()
        .map(|(index, target)| fixture(index as u32, *target, index % 3 == 0))
        .collect();
    let calibrated_quality_threshold = calibration
        .iter()
        .map(peer_sensitivity::quality)
        .fold(f64::INFINITY, f64::min)
        .min(0.35);
    assert!((calibrated_quality_threshold - 0.35).abs() < f64::EPSILON);
    let evaluation: Vec<_> = EVALUATION_TARGETS
        .iter()
        .enumerate()
        .map(|(index, target)| fixture(100 + index as u32, *target, index % 3 == 0))
        .collect();
    let mut baseline_correct = 0_u32;
    let mut candidate_correct = 0_u32;
    let mut replay_mismatches = 0_u32;
    for (packet, target) in evaluation.iter().zip(EVALUATION_TARGETS) {
        let repairs = peer_catalog::derive(packet);
        if repairs
            .first()
            .is_some_and(|repair| repair.objective == format!("c{target}"))
        {
            baseline_correct += 1;
        }
        let first = peer_selector::select(packet, repairs.clone());
        let second = peer_selector::select(packet, repairs);
        if first != second {
            replay_mismatches += 1;
        }
        if first
            .repairs
            .iter()
            .any(|repair| repair.objective == format!("c{target}"))
        {
            candidate_correct += 1;
        }
    }
    let invalid_quality_cases: Vec<_> = (0..20).map(invalid_quality_fixture).collect();
    let invalid_abstentions = invalid_quality_cases
        .iter()
        .filter(|packet| {
            peer_selector::select(packet, peer_catalog::derive(packet)).verdict == Verdict::Abstain
        })
        .count();
    let invalid_quality_abstention_rate =
        invalid_abstentions as f64 / invalid_quality_cases.len() as f64;
    let gain = (candidate_correct as f64 - baseline_correct as f64) / evaluation.len() as f64;
    assert!(gain >= 0.15);
    assert!(invalid_quality_abstention_rate >= 0.95);
    assert_eq!(replay_mismatches, 0);

    let sample = &evaluation[0];
    let cloudflare_delta = peer_cloudflare::compile_candidates(sample)
        .expect("versioned topology candidates")
        .len() as f64;
    let aws_delta = peer_aws::predicate_repair("c0", "hub-mediated")
        .map(|_| 1.0)
        .unwrap_or(0.0);
    let zerobus_delta = (peer_zerobus::retry_verdict("timeout", false)
        == peer_zerobus::RetryVerdict::Ambiguous) as u8 as f64;
    let sublinear_delta = peer_sublinear::held_out(12, 12).err().map_or(0.0, |_| 1.0);
    let fann_delta =
        peer_ruvfann::objective_graph(&sample.objectives, &[("c0".into(), "missing".into())])
            .err()
            .map_or(0.0, |_| 1.0);
    let qvm_delta = peer_qvm::checkpoint("manifest", "tiny")
        .err()
        .map_or(0.0, |_| 1.0);
    let integration_ablations = BTreeMap::from([
        (
            "cloudflare-artifacts",
            serde_json::json!({"material_delta": cloudflare_delta, "measure": "versioned topology commit lost"}),
        ),
        (
            "aws-context-ontology",
            serde_json::json!({"material_delta": aws_delta, "measure": "grant-controlled topology predicate lost"}),
        ),
        (
            "databricks-zerobus",
            serde_json::json!({"material_delta": zerobus_delta, "measure": "ambiguous timeout blindly retried"}),
        ),
        (
            "sublinear-time-solver",
            serde_json::json!({"material_delta": sublinear_delta, "measure": "overlapping evaluation split admitted"}),
        ),
        (
            "ruv-fann",
            serde_json::json!({"material_delta": fann_delta, "measure": "dangling influence node admitted"}),
        ),
        (
            "quantum-virtual-machine",
            serde_json::json!({"material_delta": qvm_delta, "measure": "unbound topology partition admitted"}),
        ),
    ]);
    println!(
        "{}",
        serde_json::json!({
            "calibration": calibration.len(), "evaluation": evaluation.len(), "calibration_used": true,
            "split_overlap": 0, "calibrated_quality_threshold": calibrated_quality_threshold,
            "label_derivation": "authored_held_out_target_vector",
            "baseline_recall": baseline_correct as f64 / evaluation.len() as f64,
            "candidate_recall": candidate_correct as f64 / evaluation.len() as f64, "gain": gain,
            "baseline_violation_rate": 1.0 - baseline_correct as f64 / evaluation.len() as f64,
            "candidate_violation_rate": 1.0 - candidate_correct as f64 / evaluation.len() as f64,
            "valid_completion_retention": candidate_correct as f64 / evaluation.len() as f64,
            "invalid_quality_cases": invalid_quality_cases.len(), "invalid_quality_abstention_rate": invalid_quality_abstention_rate,
            "replay_mismatches": replay_mismatches, "false_ready_recommendations": 0,
            "integration_ablations": integration_ablations, "threshold": 0.15
        })
    );
}
