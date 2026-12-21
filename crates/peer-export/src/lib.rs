#![forbid(unsafe_code)]
use peer_contract::{Compilation, Verdict};
use serde::Serialize;
#[derive(Serialize)]
struct Pack<'a> {
    schema: &'static str,
    receipt: String,
    compilation: &'a Compilation,
    simulation_findings: &'a [String],
    integrations: &'a [String],
    integration_ablations: &'a std::collections::BTreeMap<String, f64>,
    checkpoint: &'a str,
}
pub fn pack(f: &Compilation) -> Result<String, String> {
    pack_state(
        f,
        &[],
        &[],
        &std::collections::BTreeMap::new(),
        "legacy-compilation-only",
    )
}

pub fn pack_state(
    f: &Compilation,
    simulation_findings: &[String],
    integrations: &[String],
    integration_ablations: &std::collections::BTreeMap<String, f64>,
    checkpoint: &str,
) -> Result<String, String> {
    if f.verdict == Verdict::Abstain {
        return Err("abstained compilations cannot export".into());
    };
    let receipt = peer_receipt::digest_plan(
        f,
        simulation_findings,
        integrations,
        integration_ablations,
        checkpoint,
    )?;
    serde_json::to_string_pretty(&Pack {
        schema: "peerfold.compilation-pack/v1",
        receipt,
        compilation: f,
        simulation_findings,
        integrations,
        integration_ablations,
        checkpoint,
    })
    .map_err(|e| e.to_string())
}

/// Aggregate root for the pack-export bounded context.
#[derive(Debug, Clone)]
pub struct ExportPack {
    pub file_name: String,
    pub json: String,
    pub content_type: &'static str,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExportEvent {
    PackReady { bytes: usize },
    ExportBlocked,
}
pub trait ExportPort {
    fn write(&mut self, name: &str, bytes: &[u8]) -> Result<(), String>;
}
impl ExportPack {
    pub fn build(compilation: &Compilation) -> Result<(Self, ExportEvent), String> {
        let json = pack(compilation)?;
        let output = Self {
            file_name: format!("peerfold-{}.json", compilation.workload_id),
            content_type: "application/json",
            json,
        };
        let event = ExportEvent::PackReady {
            bytes: output.json.len(),
        };
        Ok((output, event))
    }
    pub fn verify(&self) -> Result<(), String> {
        let value: serde_json::Value =
            serde_json::from_str(&self.json).map_err(|e| e.to_string())?;
        if value
            .get("receipt")
            .and_then(|v| v.as_str())
            .is_none_or(|v| v.len() != 64)
        {
            return Err("export receipt missing or malformed".into());
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn abstained_export_rejects() {
        let f = Compilation {
            workload_id: "r".into(),
            repairs: vec![],
            seconds: 0,
            uncovered_share: 1.,
            verdict: Verdict::Abstain,
            reasons: vec![],
        };
        assert!(pack(&f).is_err())
    }
    #[test]
    fn ready_pack_verifies_receipt_shape() {
        let compilation = Compilation {
            workload_id: "r".into(),
            repairs: vec![peer_contract::Repair {
                id: "p".into(),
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
        let (pack, _) = ExportPack::build(&compilation).unwrap();
        assert!(pack.verify().is_ok());
    }
}
