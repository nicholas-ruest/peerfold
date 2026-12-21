#![forbid(unsafe_code)]
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct EcologyBrief {
    pub workload_id: String,
    pub intervention_budget: u32,
    pub minimum_completion: f64,
    pub objectives: Vec<Objective>,
    pub signals: Vec<EdgeSignal>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Objective {
    pub id: String,
    pub must_preserve: bool,
    pub weight: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct EdgeSignal {
    pub id: String,
    pub objective: String,
    pub seconds: u32,
    pub clarity: f64,
    pub channel: String,
    pub native_event: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Repair {
    pub id: String,
    pub objective: String,
    pub seconds: u32,
    pub expected_retention: f64,
    pub channel: String,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Compilation {
    pub workload_id: String,
    pub repairs: Vec<Repair>,
    pub seconds: u32,
    pub uncovered_share: f64,
    pub verdict: Verdict,
    pub reasons: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum Verdict {
    ReadyToExport,
    Abstain,
}

#[derive(Debug, Error, PartialEq)]
pub enum ContractError {
    #[error("manifest id is required")]
    MissingBrief,
    #[error("budget must be within 5..=480 seconds")]
    InvalidBudget,
    #[error("acceptance threshold must be within 0.5..=0.99")]
    InvalidThreshold,
    #[error("at least one objective is required")]
    EmptyCapabilities,
}

impl EcologyBrief {
    pub fn validate(&self) -> Result<(), ContractError> {
        if self.workload_id.trim().is_empty() {
            return Err(ContractError::MissingBrief);
        }
        if !(5..=480).contains(&self.intervention_budget) {
            return Err(ContractError::InvalidBudget);
        }
        if !(0.5..=0.99).contains(&self.minimum_completion) {
            return Err(ContractError::InvalidThreshold);
        }
        if self.objectives.is_empty() {
            return Err(ContractError::EmptyCapabilities);
        }
        Ok(())
    }
}

/// Aggregate root for the manifest-intake bounded context.
#[derive(Debug, Clone)]
pub struct BriefIntake {
    packet: EcologyBrief,
    revision: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IntakeEvent {
    Accepted { workload_id: String, revision: u64 },
    BudgetChanged { from: u32, to: u32, revision: u64 },
}

pub trait IntakeRepository {
    fn store(&mut self, aggregate: &BriefIntake) -> Result<(), String>;
}

impl BriefIntake {
    pub fn accept(packet: EcologyBrief) -> Result<(Self, IntakeEvent), ContractError> {
        packet.validate()?;
        let event = IntakeEvent::Accepted {
            workload_id: packet.workload_id.clone(),
            revision: 1,
        };
        Ok((
            Self {
                packet,
                revision: 1,
            },
            event,
        ))
    }
    pub fn change_budget(&mut self, to: u32) -> Result<IntakeEvent, ContractError> {
        if !(5..=480).contains(&to) {
            return Err(ContractError::InvalidBudget);
        }
        let from = self.packet.intervention_budget;
        self.packet.intervention_budget = to;
        self.revision += 1;
        Ok(IntakeEvent::BudgetChanged {
            from,
            to,
            revision: self.revision,
        })
    }
    pub fn packet(&self) -> &EcologyBrief {
        &self.packet
    }
    pub fn revision(&self) -> u64 {
        self.revision
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn budget_fails_closed() {
        let p = EcologyBrief {
            workload_id: "r".into(),
            intervention_budget: 0,
            minimum_completion: 0.8,
            objectives: vec![Objective {
                id: "c".into(),
                must_preserve: true,
                weight: 1.,
            }],
            signals: vec![],
        };
        assert_eq!(p.validate(), Err(ContractError::InvalidBudget));
    }
    #[test]
    fn aggregate_rejects_invalid_budget_transition() {
        let packet = EcologyBrief {
            workload_id: "manifest".into(),
            intervention_budget: 30,
            minimum_completion: 0.8,
            objectives: vec![Objective {
                id: "tool".into(),
                must_preserve: true,
                weight: 0.9,
            }],
            signals: vec![],
        };
        let (mut intake, _) = BriefIntake::accept(packet).unwrap();
        assert_eq!(intake.change_budget(2), Err(ContractError::InvalidBudget));
        assert_eq!(intake.packet().intervention_budget, 30);
    }
}
