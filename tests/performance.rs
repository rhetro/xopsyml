use serde_yaml::{Mapping, Sequence, Value};
use std::time::Instant;
use xopsyml::{focus, scope};

// =====================================================================
// Helper: Construct a massive in-memory YAML tree (array of 100,000 items)
// =====================================================================
fn build_massive_yaml(size: usize) -> Value {
    let mut seq = Sequence::new();
    for i in 0..size {
        let mut map = Mapping::new();
        map.insert(Value::String("id".into()), Value::Number(i.into()));

        // Assign "status": "failed" and an "error" message only to the last item
        if i == size - 1 {
            map.insert(
                Value::String("status".into()),
                Value::String("failed".into()),
            );
            map.insert(
                Value::String("error".into()),
                Value::String("OOM_KILLED".into()),
            );
        } else {
            map.insert(
                Value::String("status".into()),
                Value::String("running".into()),
            );
        }
        seq.push(Value::Mapping(map));
    }

    let mut root = Mapping::new();
    root.insert(
        Value::String("metadata".into()),
        Value::String("massive_list".into()),
    );
    root.insert(Value::String("items".into()), Value::Sequence(seq));
    Value::Mapping(root)
}

#[test]
fn benchmark_xopsyml_vs_manual() {
    let size = 100_000;
    println!("\n[+] Building massive YAML tree with {} items...", size);
    let mut doc = build_massive_yaml(size);

    // -----------------------------------------------------------------
    // 1. Manual Traversal (using standard serde_yaml capabilities)
    // -----------------------------------------------------------------
    let start_manual = Instant::now();
    let mut found_error_manual = None;

    if let Some(root_map) = doc.as_mapping() {
        if let Some(items) = root_map
            .get(&Value::String("items".into()))
            .and_then(|v| v.as_sequence())
        {
            for item in items {
                if let Some(item_map) = item.as_mapping() {
                    // Compare directly to avoid instantiating Value::String per iteration if possible
                    if item_map.get("status") == Some(&Value::String("failed".into())) {
                        if let Some(err) = item_map.get("error") {
                            found_error_manual = Some(err.clone());
                            break;
                        }
                    }
                }
            }
        }
    }
    let duration_manual = start_manual.elapsed();

    // -----------------------------------------------------------------
    // 2. Xopsyml Traversal (Zero-allocation declarative search via scope!)
    // -----------------------------------------------------------------
    let start_xopsyml = Instant::now();
    let mut found_error_xopsyml = None;

    scope!(doc, {
        items: [
            ..,
            { status: "failed", error: ?err }
        ]
    } => {
        found_error_xopsyml = Some(err.clone());
    });
    let duration_xopsyml = start_xopsyml.elapsed();

    // -----------------------------------------------------------------
    // 3. Xopsyml Mutable Surgery (Destructive mutation via focus!)
    // -----------------------------------------------------------------
    let start_focus = Instant::now();
    let mut surgery_success = false;

    focus!(doc, {
        items: [
            ..,
            { status: "failed", error: ?err }
        ]
    } => {
        *err = Value::String("RESOLVED".into());
        surgery_success = true;
    });
    let duration_focus = start_focus.elapsed();

    // Output results
    println!("============================================================");
    println!("🎯 Performance Results (100,000 array items)");
    println!("============================================================");
    println!("1. Manual Traversal : {:?}", duration_manual);
    println!("2. Xopsyml (scope!): {:?}", duration_xopsyml);
    println!("3. Xopsyml (focus!): {:?}", duration_focus);
    println!("============================================================");

    // Verify data integrity
    assert_eq!(found_error_manual, Some(Value::String("OOM_KILLED".into())));
    assert_eq!(
        found_error_xopsyml,
        Some(Value::String("OOM_KILLED".into()))
    );
    assert!(surgery_success);

    // Verify that it is not significantly slower than manual traversal (proving near-zero overhead)
    // (* A generous multiplier is used to account for environmental variance in CI, etc.)
    assert!(
        duration_xopsyml.as_millis() <= duration_manual.as_millis() * 3 + 5,
        "Xopsyml should have near-zero overhead compared to manual traversal"
    );
}
