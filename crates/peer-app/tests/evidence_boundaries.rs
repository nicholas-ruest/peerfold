use peer_app::{demo_packet, plan};
use peer_simulation::{rehearse, Outcome};

#[test]
fn exported_pack_binds_rust_owned_simulation_findings() {
    let planned = plan(&demo_packet()).expect("demo plan");
    let first = planned
        .compilation
        .repairs
        .first()
        .expect("selected repair");
    let outcome = Outcome {
        peer_id: first.id.clone(),
        failed: true,
        confidence: 0.9,
    };

    let finding_rate = rehearse(&planned.compilation, &[outcome]).expect("valid simulation");
    assert!(finding_rate > 0.0);

    let pack = planned.pack.expect("exportable pack");
    assert!(
        pack.contains("simulation_findings"),
        "a marked finding must cross the Rust boundary and be bound into export"
    );
}

#[test]
fn foreign_simulation_finding_rejects_without_changing_receipt() {
    let planned = plan(&demo_packet()).expect("demo plan");
    let before = planned.receipt.clone();
    let foreign = Outcome {
        peer_id: "not-in-this-compilation".into(),
        failed: true,
        confidence: 1.0,
    };

    assert!(rehearse(&planned.compilation, &[foreign]).is_err());
    assert_eq!(planned.receipt, before);
}

#[test]
fn receipt_and_pack_bind_all_six_integration_contributions() {
    let planned = plan(&demo_packet()).expect("demo plan");
    let bare_compilation_receipt =
        peer_receipt::digest(&planned.compilation).expect("compilation digest");
    let receipt = planned.receipt.as_deref().expect("plan receipt");
    let pack = planned.pack.as_deref().expect("plan pack");

    assert_ne!(
        receipt, bare_compilation_receipt,
        "the receipt must bind integration evidence, not only the selected compilation"
    );

    for integration in [
        "cloudflare artifacts",
        "aws context ontology",
        "databricks zerobus",
        "sublinear-time-solver",
        "ruv-fann",
        "quantum virtual machine",
    ] {
        assert!(
            pack.to_ascii_lowercase().contains(integration),
            "missing receipt-bound contribution for {integration}"
        );
    }

    let serialized = serde_json::to_value(&planned).expect("plan serialization");
    let ablations = serialized
        .get("integration_ablations")
        .and_then(serde_json::Value::as_object)
        .expect("six measurable integration removal ablations");
    assert_eq!(ablations.len(), 6);
}
