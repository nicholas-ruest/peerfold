#![forbid(unsafe_code)]
use peer_contract::{EcologyBrief, Repair};
pub fn derive(packet: &EcologyBrief) -> Vec<Repair> {
    packet
        .signals
        .iter()
        .map(|f| Repair {
            id: format!("history:{}", f.id),
            objective: f.objective.clone(),
            seconds: f.seconds.max(1),
            expected_retention: f.clarity.clamp(0.0, 1.0),
            channel: f.channel.clone(),
            source: "history".into(),
        })
        .collect()
}
pub fn dedupe(mut repairs: Vec<Repair>) -> Vec<Repair> {
    repairs.sort_by(|a, b| a.id.cmp(&b.id));
    repairs.dedup_by(|a, b| a.id == b.id);
    repairs
}

/// Aggregate root for the peer-catalog bounded context.
#[derive(Debug, Default)]
pub struct RepairCatalog {
    repairs: std::collections::BTreeMap<String, Repair>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CatalogEvent {
    RepairRegistered(String),
    ConflictingRepair(String),
}
pub trait CatalogPort {
    fn publish(&mut self, repairs: &[Repair]) -> Result<(), String>;
}
impl RepairCatalog {
    pub fn register(&mut self, repair: Repair) -> Result<CatalogEvent, CatalogEvent> {
        if let Some(existing) = self.repairs.get(&repair.id) {
            if existing == &repair {
                return Ok(CatalogEvent::RepairRegistered(repair.id));
            }
            return Err(CatalogEvent::ConflictingRepair(repair.id));
        }
        let id = repair.id.clone();
        self.repairs.insert(id.clone(), repair);
        Ok(CatalogEvent::RepairRegistered(id))
    }
    pub fn ordered(&self) -> Vec<Repair> {
        self.repairs.values().cloned().collect()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dedupes_identity() {
        let p = Repair {
            id: "x".into(),
            objective: "c".into(),
            seconds: 1,
            expected_retention: 0.2,
            channel: "a".into(),
            source: "h".into(),
        };
        assert_eq!(dedupe(vec![p.clone(), p]).len(), 1);
    }
    #[test]
    fn conflicting_peer_identity_is_not_overwritten() {
        let mut catalog = RepairCatalog::default();
        let a = Repair {
            id: "p".into(),
            objective: "one".into(),
            seconds: 2,
            expected_retention: 0.5,
            channel: "a".into(),
            source: "history".into(),
        };
        let mut b = a.clone();
        b.objective = "two".into();
        catalog.register(a).unwrap();
        assert!(catalog.register(b).is_err());
        assert_eq!(catalog.ordered()[0].objective, "one");
    }
}
