#![forbid(unsafe_code)]
use peer_contract::{EcologyBrief, Objective};
pub fn must_preserve(packet: &EcologyBrief) -> Vec<Objective> {
    let mut c: Vec<_> = packet
        .objectives
        .iter()
        .filter(|c| c.must_preserve)
        .cloned()
        .collect();
    c.sort_by(|a, b| b.weight.total_cmp(&a.weight).then_with(|| a.id.cmp(&b.id)));
    c
}
pub fn has_objective(packet: &EcologyBrief, id: &str) -> bool {
    packet.objectives.iter().any(|c| c.id == id)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stable_sort() {
        let p = EcologyBrief {
            workload_id: "r".into(),
            intervention_budget: 5,
            minimum_completion: 0.8,
            objectives: vec![
                Objective {
                    id: "b".into(),
                    must_preserve: true,
                    weight: 1.,
                },
                Objective {
                    id: "a".into(),
                    must_preserve: true,
                    weight: 1.,
                },
            ],
            signals: vec![],
        };
        assert_eq!(must_preserve(&p)[0].id, "a");
    }
}
