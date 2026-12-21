#![forbid(unsafe_code)]
use peer_contract::Repair;
use std::collections::BTreeMap;
pub fn discounts(repairs: &[Repair]) -> BTreeMap<String, f64> {
    let mut counts = BTreeMap::new();
    for p in repairs {
        *counts.entry(p.channel.clone()).or_insert(0usize) += 1;
    }
    counts
        .into_iter()
        .map(|(k, n)| (k, 1.0 / (n as f64).sqrt()))
        .collect()
}
pub fn independent_sources(repairs: &[Repair]) -> usize {
    repairs
        .iter()
        .map(|p| &p.channel)
        .collect::<std::collections::BTreeSet<_>>()
        .len()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn duplicates_discount() {
        let p = Repair {
            id: "1".into(),
            objective: "c".into(),
            seconds: 1,
            expected_retention: 1.,
            channel: "same".into(),
            source: "x".into(),
        };
        assert!(discounts(&[p.clone(), p])["same"] < 1.0);
    }
}
