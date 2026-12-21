#![forbid(unsafe_code)]
use peer_contract::EdgeSignal;
pub fn signal_weight(f: &EdgeSignal) -> f64 {
    let seen = if f.native_event { 1.0 } else { 0.55 };
    (f.clarity.clamp(0.0, 1.0) * seen) / (f.seconds.max(1) as f64).sqrt()
}
pub fn native_event_coverage(items: &[EdgeSignal]) -> f64 {
    if items.is_empty() {
        return 0.0;
    }
    items.iter().filter(|f| f.native_event).count() as f64 / items.len() as f64
}

/// Aggregate root for the topology-signal-memory bounded context.
#[derive(Debug, Default)]
pub struct EdgeSignalMemory {
    signals: Vec<EdgeSignal>,
    identities: std::collections::BTreeSet<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HistoryEvent {
    EdgeSignalRemembered(String),
    DuplicateRejected(String),
}

pub trait HistoryPort {
    fn append(&mut self, signal: &EdgeSignal) -> Result<(), String>;
}

impl EdgeSignalMemory {
    pub fn remember(&mut self, signal: EdgeSignal) -> Result<HistoryEvent, HistoryEvent> {
        if !self.identities.insert(signal.id.clone()) {
            return Err(HistoryEvent::DuplicateRejected(signal.id));
        }
        let id = signal.id.clone();
        self.signals.push(signal);
        Ok(HistoryEvent::EdgeSignalRemembered(id))
    }
    pub fn signals(&self) -> &[EdgeSignal] {
        &self.signals
    }
    pub fn coverage(&self) -> f64 {
        native_event_coverage(&self.signals)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_event_wins() {
        let mut f = EdgeSignal {
            id: "f".into(),
            objective: "c".into(),
            seconds: 9,
            clarity: 0.9,
            channel: "a".into(),
            native_event: false,
        };
        let x = signal_weight(&f);
        f.native_event = true;
        assert!(signal_weight(&f) > x);
    }
    #[test]
    fn duplicate_identity_is_rejected_without_mutation() {
        let failure = EdgeSignal {
            id: "same".into(),
            objective: "tool".into(),
            seconds: 2,
            clarity: 0.8,
            channel: "incident".into(),
            native_event: true,
        };
        let mut memory = EdgeSignalMemory::default();
        assert!(memory.remember(failure.clone()).is_ok());
        assert!(memory.remember(failure).is_err());
        assert_eq!(memory.signals().len(), 1);
    }
}
