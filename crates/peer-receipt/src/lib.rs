#![forbid(unsafe_code)]
use peer_contract::Compilation;
use serde::Serialize;
use sha2::{Digest, Sha256};
pub fn digest(f: &Compilation) -> Result<String, String> {
    let bytes = serde_json::to_vec(f).map_err(|e| e.to_string())?;
    let mut h = Sha256::new();
    h.update(b"peerfold:receipt:v1");
    h.update(bytes);
    Ok(format!("{:x}", h.finalize()))
}

#[derive(Serialize)]
struct PlanEvidence<'a> {
    compilation: &'a Compilation,
    simulation_findings: &'a [String],
    integrations: &'a [String],
    integration_ablations: &'a std::collections::BTreeMap<String, f64>,
    checkpoint: &'a str,
}

/// Binds every Rust-owned input that makes an exported compilation reproducible.
pub fn digest_plan(
    compilation: &Compilation,
    simulation_findings: &[String],
    integrations: &[String],
    integration_ablations: &std::collections::BTreeMap<String, f64>,
    checkpoint: &str,
) -> Result<String, String> {
    let bytes = serde_json::to_vec(&PlanEvidence {
        compilation,
        simulation_findings,
        integrations,
        integration_ablations,
        checkpoint,
    })
    .map_err(|error| error.to_string())?;
    let mut hasher = Sha256::new();
    hasher.update(b"peerfold:plan-receipt:v2");
    hasher.update(bytes);
    Ok(format!("{:x}", hasher.finalize()))
}
pub fn short(d: &str) -> Result<&str, &'static str> {
    d.get(..12)
        .filter(|_| d.len() == 64)
        .ok_or("invalid receipt digest")
}

/// Aggregate root for the receipt-ledger bounded context.
#[derive(Debug, Default)]
pub struct ReceiptLedger {
    entries: std::collections::BTreeMap<String, String>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReceiptEvent {
    Appended(String),
    Duplicate(String),
    Conflict(String),
}
pub trait ReceiptPort {
    fn append(&mut self, manifest: &str, digest: &str) -> Result<(), String>;
}
impl ReceiptLedger {
    pub fn record(
        &mut self,
        manifest: &str,
        compilation: &Compilation,
    ) -> Result<ReceiptEvent, String> {
        let d = digest(compilation)?;
        match self.entries.get(manifest) {
            Some(existing) if existing == &d => Ok(ReceiptEvent::Duplicate(d)),
            Some(_) => Err("receipt conflict for immutable manifest".into()),
            None => {
                self.entries.insert(manifest.into(), d.clone());
                Ok(ReceiptEvent::Appended(d))
            }
        }
    }
    pub fn get(&self, manifest: &str) -> Option<&str> {
        self.entries.get(manifest).map(String::as_str)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn malformed_digest_rejects() {
        assert!(short("abc").is_err())
    }
    #[test]
    fn conflicting_receipt_does_not_overwrite_ledger() {
        let mut ledger = ReceiptLedger::default();
        let mut compilation = Compilation {
            workload_id: "r".into(),
            repairs: vec![],
            seconds: 0,
            uncovered_share: 1.0,
            verdict: peer_contract::Verdict::Abstain,
            reasons: vec![],
        };
        ledger.record("r", &compilation).unwrap();
        let original = ledger.get("r").unwrap().to_string();
        compilation.seconds = 1;
        assert!(ledger.record("r", &compilation).is_err());
        assert_eq!(ledger.get("r"), Some(original.as_str()));
    }
}
