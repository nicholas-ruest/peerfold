#![forbid(unsafe_code)]
use sha2::{Digest, Sha256};

pub const REVISION: &str = "b8930802741c1680ad59dacc8d77a507836df4b9";

pub fn checkpoint(workload: &str, manifest: &str) -> Result<String, &'static str> {
    if workload.trim().is_empty() || manifest.len() < 8 {
        return Err("QVM partition requires workload identity and bounded manifest");
    }
    let mut hasher = Sha256::new();
    hasher.update(b"qvm:peerfold-buffer-partition:v1");
    hasher.update(workload);
    hasher.update(manifest);
    Ok(format!("{:x}", hasher.finalize()))
}

pub fn buffer_partition(
    nodes: usize,
    tile: usize,
    buffer: usize,
) -> Result<Vec<(usize, usize)>, &'static str> {
    if nodes == 0 || tile == 0 || buffer >= tile {
        return Err("invalid QVM partition shape");
    }
    let mut out = Vec::new();
    let mut start = 0;
    while start < nodes {
        let end = (start + tile).min(nodes);
        out.push((start, end));
        if end == nodes {
            break;
        }
        start = start.saturating_add(tile - buffer);
    }
    Ok(out)
}

pub fn matches(receipt: &str, recomputed: &str) -> bool {
    receipt.len() == 64 && receipt == recomputed
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn short_manifest_rejects() {
        assert!(checkpoint("demo", "tiny").is_err());
    }
    #[test]
    fn partition_keeps_overlap_buffer() {
        assert_eq!(buffer_partition(7, 4, 1).unwrap(), vec![(0, 4), (3, 7)]);
    }
}
