#![forbid(unsafe_code)]
use peer_contract::{EcologyBrief, Repair};

/// Cloudflare Artifacts SDK 0.1.0: accepted workspace state becomes a versioned commit.
pub const REVISION: &str = "791feea8061f6260348747c2b1c8de66481e6c6e";

pub fn compile_candidates(manifest: &EcologyBrief) -> Result<Vec<Repair>, &'static str> {
    if manifest.signals.is_empty() {
        return Err("Artifacts commit requires at least one bounded interaction signal");
    }
    Ok(manifest
        .signals
        .iter()
        .map(|signal| Repair {
            id: format!("commit:{}", signal.id),
            objective: signal.objective.clone(),
            seconds: signal.seconds.max(2),
            expected_retention: signal.clarity.clamp(0.0, 1.0),
            channel: signal.channel.clone(),
            source: format!("cloudflare-artifacts@{}", &REVISION[..8]),
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use peer_contract::{EcologyBrief, Objective};

    #[test]
    fn empty_artifact_commit_rejects() {
        let manifest = EcologyBrief {
            workload_id: "demo".into(),
            intervention_budget: 30,
            minimum_completion: 0.8,
            objectives: vec![Objective {
                id: "objective".into(),
                must_preserve: true,
                weight: 1.0,
            }],
            signals: vec![],
        };
        assert!(compile_candidates(&manifest).is_err());
    }
}
