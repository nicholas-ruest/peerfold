#![forbid(unsafe_code)]
use peer_contract::{EcologyBrief, Repair};
use peer_history::native_event_coverage;
pub fn quality(packet: &EcologyBrief) -> f64 {
    let coverage = native_event_coverage(&packet.signals);
    let must_preserve = packet.objectives.iter().filter(|c| c.must_preserve).count();
    if must_preserve == 0 {
        0.0
    } else {
        (coverage * 0.7 + (packet.signals.len().min(8) as f64 / 8.0) * 0.3).clamp(0.0, 1.0)
    }
}
pub fn proof_value(p: &Repair, weight: f64, discount: f64) -> f64 {
    p.expected_retention.clamp(0., 1.) * weight.clamp(0., 1.) * discount / p.seconds.max(1) as f64
}
pub fn uncovered_share(packet: &EcologyBrief) -> f64 {
    (1.0 - quality(packet)).clamp(0., 1.)
}

/// Aggregate root for the decision-sensitivity bounded context.
#[derive(Debug, Clone)]
pub struct SensitivityMap {
    quality: f64,
    unexplained: f64,
    values: std::collections::BTreeMap<String, f64>,
}
#[derive(Debug, Clone, PartialEq)]
pub enum SensitivityEvent {
    Attributed { repairs: usize, unexplained: f64 },
    Abstained { quality: f64 },
}
pub trait SensitivityPort {
    fn record(&mut self, map: &SensitivityMap) -> Result<(), String>;
}
impl SensitivityMap {
    pub fn attribute(
        packet: &EcologyBrief,
        repairs: &[Repair],
    ) -> Result<(Self, SensitivityEvent), SensitivityEvent> {
        let q = quality(packet);
        if q < 0.35 {
            return Err(SensitivityEvent::Abstained { quality: q });
        }
        let values = repairs
            .iter()
            .map(|p| {
                let c = packet
                    .objectives
                    .iter()
                    .find(|c| c.id == p.objective)
                    .map_or(0.2, |c| c.weight);
                (p.id.clone(), proof_value(p, c, 1.0))
            })
            .collect();
        let unexplained = uncovered_share(packet);
        Ok((
            Self {
                quality: q,
                unexplained,
                values,
            },
            SensitivityEvent::Attributed {
                repairs: repairs.len(),
                unexplained,
            },
        ))
    }
    pub fn value(&self, id: &str) -> Option<f64> {
        self.values.get(id).copied()
    }
    pub fn quality(&self) -> f64 {
        self.quality
    }
    pub fn unexplained(&self) -> f64 {
        self.unexplained
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_changes_abstains() {
        let p = EcologyBrief {
            workload_id: "r".into(),
            intervention_budget: 10,
            minimum_completion: 0.8,
            objectives: vec![],
            signals: vec![],
        };
        assert_eq!(quality(&p), 0.0);
    }
    #[test]
    fn low_quality_map_abstains_instead_of_fabricating_values() {
        let packet = EcologyBrief {
            workload_id: "r".into(),
            intervention_budget: 10,
            minimum_completion: 0.8,
            objectives: vec![peer_contract::Objective {
                id: "c".into(),
                must_preserve: true,
                weight: 1.0,
            }],
            signals: vec![],
        };
        assert!(matches!(
            SensitivityMap::attribute(&packet, &[]),
            Err(SensitivityEvent::Abstained { .. })
        ));
    }
}
