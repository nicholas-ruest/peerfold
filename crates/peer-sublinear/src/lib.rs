#![forbid(unsafe_code)]
use peer_contract::Repair;

pub const REVISION: &str = "b945e269ea1a910d0d7ce6e3eea4aa2ecf4aa191";

pub fn influence_signature(repair: &Repair) -> Result<String, &'static str> {
    if repair.objective.trim().is_empty() || repair.seconds == 0 {
        return Err("sublinear influence signature requires objective and duration");
    }
    Ok(format!(
        "{}:{}:{}:{:0.3}",
        repair.id, repair.objective, repair.seconds, repair.expected_retention
    ))
}

/// Bounded Neumann propagation used to estimate residual peer influence.
pub fn propagate(seed: &[f64], coupling: f64, terms: usize) -> Result<Vec<f64>, &'static str> {
    if seed.is_empty() || !(0.0..1.0).contains(&coupling) || !(1..=32).contains(&terms) {
        return Err("invalid propagation domain");
    }
    let mut out = seed.to_vec();
    let mut power = seed.to_vec();
    for _ in 1..terms {
        power.rotate_right(1);
        for value in &mut power {
            *value *= coupling;
        }
        for (total, value) in out.iter_mut().zip(&power) {
            *total += value;
        }
    }
    Ok(out)
}

pub fn held_out(calibration_seed: u64, evaluation_seed: u64) -> Result<(), &'static str> {
    if calibration_seed == evaluation_seed {
        Err("calibration and evaluation must be disjoint")
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn overlapping_split_rejects() {
        assert!(held_out(12, 12).is_err());
    }
    #[test]
    fn propagation_is_bounded_and_deterministic() {
        let a = propagate(&[1.0, 0.0, 0.0], 0.2, 4).unwrap();
        assert_eq!(a, propagate(&[1.0, 0.0, 0.0], 0.2, 4).unwrap());
        assert!(a.iter().sum::<f64>() < 1.25);
    }
}
