#![forbid(unsafe_code)]
use peer_contract::{Compilation, Verdict};
#[derive(Debug, Clone, PartialEq)]
pub struct Outcome {
    pub peer_id: String,
    pub failed: bool,
    pub confidence: f64,
}
pub fn rehearse(compilation: &Compilation, outcomes: &[Outcome]) -> Result<f64, &'static str> {
    if compilation.verdict == Verdict::Abstain {
        return Err("abstained compilation cannot rehearse");
    };
    if outcomes
        .iter()
        .any(|o| !compilation.repairs.iter().any(|p| p.id == o.peer_id))
    {
        return Err("outcome references repair outside compilation");
    };
    let total = outcomes.len().max(1) as f64;
    Ok(outcomes
        .iter()
        .map(|o| {
            if o.failed {
                o.confidence.clamp(0., 1.)
            } else {
                0.
            }
        })
        .sum::<f64>()
        / total)
}

/// Aggregate root for the sandbox-simulation bounded context.
#[derive(Debug, Clone)]
pub struct Simulation {
    manifest: String,
    outcomes: std::collections::BTreeMap<String, Outcome>,
    closed: bool,
}
#[derive(Debug, Clone, PartialEq)]
pub enum SimulationEvent {
    FindingRecorded(String),
    Closed { finding_rate: f64 },
}
pub trait SimulationPort {
    fn execute(&mut self, peer_id: &str) -> Result<Outcome, String>;
}
impl Simulation {
    pub fn begin(compilation: &Compilation) -> Result<Self, &'static str> {
        if compilation.verdict == Verdict::Abstain {
            return Err("cannot begin abstained simulation");
        }
        Ok(Self {
            manifest: compilation.workload_id.clone(),
            outcomes: std::collections::BTreeMap::new(),
            closed: false,
        })
    }
    pub fn record(
        &mut self,
        compilation: &Compilation,
        outcome: Outcome,
    ) -> Result<SimulationEvent, &'static str> {
        if self.closed {
            return Err("simulation is closed");
        }
        if self.manifest != compilation.workload_id
            || !compilation.repairs.iter().any(|p| p.id == outcome.peer_id)
        {
            return Err("outcome does not belong to simulation");
        }
        let id = outcome.peer_id.clone();
        self.outcomes.insert(id.clone(), outcome);
        Ok(SimulationEvent::FindingRecorded(id))
    }
    pub fn close(&mut self, compilation: &Compilation) -> Result<SimulationEvent, &'static str> {
        let values: Vec<_> = self.outcomes.values().cloned().collect();
        let rate = rehearse(compilation, &values)?;
        self.closed = true;
        Ok(SimulationEvent::Closed { finding_rate: rate })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use peer_contract::Compilation;
    #[test]
    fn abstention_stays_closed() {
        let f = Compilation {
            workload_id: "r".into(),
            repairs: vec![],
            seconds: 0,
            uncovered_share: 1.,
            verdict: Verdict::Abstain,
            reasons: vec![],
        };
        assert!(rehearse(&f, &[]).is_err())
    }
    #[test]
    fn foreign_outcome_is_rejected() {
        let compilation = Compilation {
            workload_id: "r".into(),
            repairs: vec![peer_contract::Repair {
                id: "inside".into(),
                objective: "c".into(),
                seconds: 2,
                expected_retention: 0.5,
                channel: "a".into(),
                source: "s".into(),
            }],
            seconds: 2,
            uncovered_share: 0.2,
            verdict: Verdict::ReadyToExport,
            reasons: vec![],
        };
        let mut simulation = Simulation::begin(&compilation).unwrap();
        let outcome = Outcome {
            peer_id: "outside".into(),
            failed: true,
            confidence: 1.0,
        };
        assert!(simulation.record(&compilation, outcome).is_err());
    }
}
