#![forbid(unsafe_code)]
use peer_contract::Objective;
use std::collections::{BTreeMap, BTreeSet};
pub const REVISION: &str = "02431fd3b3d5639f38feee8f964ec9a8bcc27fc5";
pub fn objective_graph(
    items: &[Objective],
    edges: &[(String, String)],
) -> Result<BTreeMap<String, BTreeSet<String>>, &'static str> {
    let ids: BTreeSet<_> = items.iter().map(|c| c.id.clone()).collect();
    let mut out: BTreeMap<String, BTreeSet<String>> =
        ids.iter().map(|i| (i.clone(), BTreeSet::new())).collect();
    for (a, b) in edges {
        if !ids.contains(a) || !ids.contains(b) {
            return Err("ruv-FANN influence graph contains a dangling objective edge");
        };
        out.get_mut(a).expect("known source").insert(b.clone());
    }
    Ok(out)
}

pub fn retention_score(observed_completion: f64, influence: f64) -> Result<f64, &'static str> {
    if !(0.0..=1.0).contains(&observed_completion) || influence < 0.0 || !influence.is_finite() {
        return Err("invalid ruv-FANN feature domain");
    }
    Ok((1.0 / (1.0 + (-(3.2 * observed_completion - 1.4 * influence)).exp())).clamp(0.0, 1.0))
}

/// Aggregate root for the objective-graph bounded context.
#[derive(Debug)]
pub struct ObjectiveMap {
    nodes: BTreeMap<String, BTreeSet<String>>,
    epoch: u64,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GraphEvent {
    Rebuilt {
        nodes: usize,
        edges: usize,
        epoch: u64,
    },
}
pub trait GraphPort {
    fn persist(
        &mut self,
        epoch: u64,
        nodes: &BTreeMap<String, BTreeSet<String>>,
    ) -> Result<(), String>;
}
impl ObjectiveMap {
    pub fn rebuild(
        items: &[Objective],
        edges: &[(String, String)],
        epoch: u64,
    ) -> Result<(Self, GraphEvent), &'static str> {
        if epoch == 0 {
            return Err("graph epoch must be positive");
        }
        let nodes = objective_graph(items, edges)?;
        let edge_count = nodes.values().map(BTreeSet::len).sum();
        let event = GraphEvent::Rebuilt {
            nodes: nodes.len(),
            edges: edge_count,
            epoch,
        };
        Ok((Self { nodes, epoch }, event))
    }
    pub fn descendants(&self, id: &str) -> Option<&BTreeSet<String>> {
        self.nodes.get(id)
    }
    pub fn epoch(&self) -> u64 {
        self.epoch
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dangling_rejects() {
        let c = Objective {
            id: "a".into(),
            must_preserve: true,
            weight: 1.,
        };
        assert!(objective_graph(&[c], &[("a".into(), "b".into())]).is_err())
    }
    #[test]
    fn zero_epoch_is_rejected() {
        let objective = Objective {
            id: "a".into(),
            must_preserve: true,
            weight: 1.0,
        };
        assert!(ObjectiveMap::rebuild(&[objective], &[], 0).is_err());
    }
    #[test]
    fn lower_influence_improves_retention() {
        assert!(retention_score(0.9, 0.1).unwrap() > retention_score(0.9, 0.8).unwrap());
    }
}
