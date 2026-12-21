#![forbid(unsafe_code)]
use peer_contract::Repair;

/// AWS Context Ontology Accelerator 0.4.1 grant-controlled predicate boundary.
pub const REVISION: &str = "5d3d4a9df8890887e1edba36b4ae7630774968ba";

pub fn predicate_repair(objective: &str, boundary: &str) -> Result<Repair, &'static str> {
    let supported = [
        "hub-mediated",
        "one-task-memory",
        "independent-verifier",
        "aggregate-action-check",
    ];
    if !supported.contains(&boundary) {
        return Err("unknown AWS COA predicate grant");
    }
    if objective.trim().is_empty() {
        return Err("predicate repair requires an objective identity");
    }
    Ok(Repair {
        id: format!("predicate:{objective}:{boundary}"),
        objective: objective.into(),
        seconds: 6,
        expected_retention: 0.68,
        channel: format!("predicate:{objective}"),
        source: format!("aws-context-ontology@{}", &REVISION[..8]),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unknown_predicate_rejects() {
        assert!(predicate_repair("trust", "remote-follow").is_err());
    }
}
