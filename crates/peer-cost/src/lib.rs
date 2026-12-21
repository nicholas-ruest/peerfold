#![forbid(unsafe_code)]
use peer_contract::Repair;
pub fn total_seconds(repairs: &[Repair]) -> u32 {
    repairs.iter().map(|p| p.seconds).sum()
}
pub fn within_budget(repairs: &[Repair], budget: u32) -> bool {
    total_seconds(repairs) <= budget
}
pub fn efficiency(p: &Repair) -> f64 {
    p.expected_retention / p.seconds.max(1) as f64
}

/// Aggregate root for the evidence-economics bounded context.
#[derive(Debug, Clone)]
pub struct CompilationBudget {
    limit: u32,
    reserved: u32,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BudgetEvent {
    Reserved {
        repair: String,
        seconds: u32,
        remaining: u32,
    },
}
pub trait CostPort {
    fn quote(&self, repair: &Repair) -> Result<u32, String>;
}
impl CompilationBudget {
    pub fn new(limit: u32) -> Result<Self, &'static str> {
        if limit < 5 {
            Err("compilation budget below minimum")
        } else {
            Ok(Self { limit, reserved: 0 })
        }
    }
    pub fn reserve(&mut self, repair: &Repair) -> Result<BudgetEvent, &'static str> {
        if self.reserved.saturating_add(repair.seconds) > self.limit {
            return Err("repair exceeds remaining budget");
        }
        self.reserved += repair.seconds;
        Ok(BudgetEvent::Reserved {
            repair: repair.id.clone(),
            seconds: repair.seconds,
            remaining: self.limit - self.reserved,
        })
    }
    pub fn remaining(&self) -> u32 {
        self.limit - self.reserved
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn includes_every_repair() {
        let p = Repair {
            id: "x".into(),
            objective: "c".into(),
            seconds: 7,
            expected_retention: 0.2,
            channel: "a".into(),
            source: "s".into(),
        };
        assert_eq!(total_seconds(&[p.clone(), p]), 14);
    }
    #[test]
    fn failed_reservation_preserves_remaining_budget() {
        let mut budget = CompilationBudget::new(5).unwrap();
        let repair = Repair {
            id: "slow".into(),
            objective: "c".into(),
            seconds: 6,
            expected_retention: 1.0,
            channel: "a".into(),
            source: "s".into(),
        };
        assert!(budget.reserve(&repair).is_err());
        assert_eq!(budget.remaining(), 5);
    }
}
