#![forbid(unsafe_code)]
use peer_contract::EcologyBrief;
pub fn parse_bounded(input: &str) -> Result<EcologyBrief, String> {
    if input.len() > 128_000 {
        return Err("packet exceeds 128KB".into());
    }
    let packet: EcologyBrief =
        serde_json::from_str(input).map_err(|e| format!("invalid packet: {e}"))?;
    packet.validate().map_err(|e| e.to_string())?;
    Ok(packet)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_unknown() {
        assert!(parse_bounded(r#"{"workload_id":"x","intervention_budget":30,"minimum_completion":0.8,"objectives":[],"signals":[],"raw":"secret"}"#).is_err());
    }
}
