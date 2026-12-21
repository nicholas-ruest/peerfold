#![forbid(unsafe_code)]

/// Databricks Zerobus TypeScript 1.6.0 retryability and terminal-cause boundary.
pub const REVISION: &str = "f24428a7c445e6d55ed84862c8609df572592c55";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BriefDocument {
    pub format: String,
    pub bytes: usize,
    pub model_key: String,
    pub contains_external_uri: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RetryVerdict {
    Retryable,
    Terminal,
    Ambiguous,
}

pub fn retry_verdict(code: &str, confirmed: bool) -> RetryVerdict {
    match (code, confirmed) {
        (_, true) => RetryVerdict::Terminal,
        ("backpressure" | "token-expired", false) => RetryVerdict::Retryable,
        ("timeout", false) => RetryVerdict::Ambiguous,
        _ => RetryVerdict::Terminal,
    }
}

pub fn validate(document: &BriefDocument) -> Result<(), &'static str> {
    if !["json", "markdown", "text"].contains(&document.format.as_str()) {
        return Err("unsupported manifest document format");
    }
    if document.bytes == 0 || document.bytes > 131_072 {
        return Err("manifest document must be within 1..=131072 bytes");
    }
    if document.model_key.trim().is_empty() {
        return Err("model key identity required");
    }
    if document.contains_external_uri {
        return Err("external document fetch is outside the local-first boundary");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn remote_document_rejects() {
        let document = BriefDocument {
            format: "markdown".into(),
            bytes: 100,
            model_key: "bounded-converter".into(),
            contains_external_uri: true,
        };
        assert!(validate(&document).is_err());
    }
    #[test]
    fn ambiguous_timeout_is_not_blindly_retried() {
        assert_eq!(retry_verdict("timeout", false), RetryVerdict::Ambiguous);
    }
}
