#![forbid(unsafe_code)]
use peer_channel::discounts;
use peer_contract::{Compilation, EcologyBrief, Repair, Verdict};
use peer_cost::total_seconds;
use peer_sensitivity::{proof_value, quality, uncovered_share};
pub fn select(packet: &EcologyBrief, mut repairs: Vec<Repair>) -> Compilation {
    let q = quality(packet);
    if q < 0.35 {
        return Compilation {
            workload_id: packet.workload_id.clone(),
            repairs: vec![],
            seconds: 0,
            uncovered_share: uncovered_share(packet),
            verdict: Verdict::Abstain,
            reasons: vec!["evidence quality below 0.35".into()],
        };
    }
    let ds = discounts(&repairs);
    repairs.sort_by(|a, b| {
        let ca = packet
            .objectives
            .iter()
            .find(|c| c.id == a.objective)
            .map_or(0.2, |c| c.weight);
        let cb = packet
            .objectives
            .iter()
            .find(|c| c.id == b.objective)
            .map_or(0.2, |c| c.weight);
        proof_value(b, cb, ds[&b.channel])
            .total_cmp(&proof_value(a, ca, ds[&a.channel]))
            .then_with(|| a.id.cmp(&b.id))
    });
    let mut chosen = Vec::new();
    let mut spent = 0;
    for p in repairs {
        if spent + p.seconds <= packet.intervention_budget {
            spent += p.seconds;
            chosen.push(p)
        }
    }
    let verdict = if chosen.is_empty() {
        Verdict::Abstain
    } else {
        Verdict::ReadyToExport
    };
    Compilation {
        workload_id: packet.workload_id.clone(),
        seconds: total_seconds(&chosen),
        repairs: chosen,
        uncovered_share: uncovered_share(packet),
        verdict,
        reasons: vec![
            format!("quality={q:0.3}"),
            format!("budget={}m", packet.intervention_budget),
        ],
    }
}

/// Aggregate root for the test-compilation bounded context.
#[derive(Debug, Clone)]
pub struct TestCompilation {
    compilation: Compilation,
    revision: u64,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompilationEvent {
    Minted {
        manifest: String,
        repairs: usize,
        revision: u64,
    },
    Reordered {
        revision: u64,
    },
}
pub trait CompilationRepository {
    fn save(&mut self, compilation: &TestCompilation) -> Result<(), String>;
}
impl TestCompilation {
    pub fn mint(
        packet: &EcologyBrief,
        repairs: Vec<Repair>,
    ) -> Result<(Self, CompilationEvent), &'static str> {
        let compilation = select(packet, repairs);
        if compilation.verdict == Verdict::Abstain {
            return Err("abstained selection cannot mint a compilation");
        }
        let event = CompilationEvent::Minted {
            manifest: compilation.workload_id.clone(),
            repairs: compilation.repairs.len(),
            revision: 1,
        };
        Ok((
            Self {
                compilation,
                revision: 1,
            },
            event,
        ))
    }
    pub fn reorder(&mut self, ids: &[String]) -> Result<CompilationEvent, &'static str> {
        if ids.len() != self.compilation.repairs.len() {
            return Err("order must include every repair");
        }
        let mut ordered = Vec::new();
        for id in ids {
            let p = self
                .compilation
                .repairs
                .iter()
                .find(|p| &p.id == id)
                .ok_or("unknown repair in order")?;
            if ordered.iter().any(|x: &Repair| x.id == p.id) {
                return Err("duplicate repair in order");
            }
            ordered.push(p.clone());
        }
        self.compilation.repairs = ordered;
        self.revision += 1;
        Ok(CompilationEvent::Reordered {
            revision: self.revision,
        })
    }
    pub fn compilation(&self) -> &Compilation {
        &self.compilation
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use peer_contract::{EdgeSignal, Objective};
    #[test]
    fn never_spends_over_budget() {
        let p = EcologyBrief {
            workload_id: "r".into(),
            intervention_budget: 5,
            minimum_completion: 0.8,
            objectives: vec![Objective {
                id: "c".into(),
                must_preserve: true,
                weight: 1.,
            }],
            signals: vec![EdgeSignal {
                id: "f".into(),
                objective: "c".into(),
                seconds: 6,
                clarity: 1.,
                channel: "a".into(),
                native_event: true,
            }],
        };
        let x = Repair {
            id: "p".into(),
            objective: "c".into(),
            seconds: 6,
            expected_retention: 1.,
            channel: "a".into(),
            source: "h".into(),
        };
        assert_eq!(select(&p, vec![x]).seconds, 0);
    }
    #[test]
    fn forged_reorder_preserves_original_compilation() {
        let packet = EcologyBrief {
            workload_id: "r".into(),
            intervention_budget: 8,
            minimum_completion: 0.8,
            objectives: vec![Objective {
                id: "c".into(),
                must_preserve: true,
                weight: 1.0,
            }],
            signals: vec![EdgeSignal {
                id: "f".into(),
                objective: "c".into(),
                seconds: 4,
                clarity: 1.0,
                channel: "a".into(),
                native_event: true,
            }],
        };
        let repair = Repair {
            id: "p".into(),
            objective: "c".into(),
            seconds: 4,
            expected_retention: 1.0,
            channel: "a".into(),
            source: "h".into(),
        };
        let (mut compilation, _) = TestCompilation::mint(&packet, vec![repair]).unwrap();
        assert!(compilation.reorder(&["forged".into()]).is_err());
        assert_eq!(compilation.compilation().repairs[0].id, "p");
    }
}
