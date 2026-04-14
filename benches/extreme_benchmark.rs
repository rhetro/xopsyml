use criterion::{black_box, criterion_group, criterion_main, Criterion};
use serde_yaml::{Mapping, Sequence, Value};
use xopsyml::{focus, scope};

// Construct a deep-nested YAML tree with 1,000,000 items
fn build_extreme_yaml(size: usize) -> Value {
    let mut seq = Sequence::new();
    for i in 0..size {
        let mut map = Mapping::new();
        map.insert(Value::String("id".into()), Value::Number(i.into()));

        let mut payload = Mapping::new();
        if i == size - 1 {
            payload.insert(Value::String("target".into()), Value::Bool(true));
            payload.insert(
                Value::String("value".into()),
                Value::String("LIMIT_BREAK".into()),
            );
            payload.insert(
                Value::String("secret_key".into()),
                Value::String("XXXX".into()),
            );
        } else {
            payload.insert(Value::String("target".into()), Value::Bool(false));
            payload.insert(
                Value::String("value".into()),
                Value::String("normal".into()),
            );
        }
        map.insert(Value::String("payload".into()), Value::Mapping(payload));

        seq.push(Value::Mapping(map));
    }

    let mut root = Mapping::new();
    root.insert(Value::String("dataset".into()), Value::Sequence(seq));
    Value::Mapping(root)
}

fn bench_extreme_limits(c: &mut Criterion) {
    let size = 1_000_000;
    let mut doc = build_extreme_yaml(size);

    // Limit the sample size for the benchmark group since scanning 1,000,000 items is time-consuming
    let mut group = c.benchmark_group("Extreme YAML (1,000,000 items)");
    group.sample_size(10);

    // 1. Manual Traversal
    group.bench_function("Manual Traversal", |b| {
        b.iter(|| {
            let mut manual_val = String::new();
            if let Some(root_map) = doc.as_mapping() {
                if let Some(dataset) = root_map
                    .get(&Value::String("dataset".into()))
                    .and_then(|v| v.as_sequence())
                {
                    for item in dataset {
                        if let Some(item_map) = item.as_mapping() {
                            if let Some(payload) = item_map
                                .get(&Value::String("payload".into()))
                                .and_then(|v| v.as_mapping())
                            {
                                if payload.get("target") == Some(&Value::Bool(true)) {
                                    if let Some(v) = payload.get("value").and_then(|v| v.as_str()) {
                                        manual_val = v.to_string();
                                        break; // Greedy match
                                    }
                                }
                            }
                        }
                    }
                }
            }
            black_box(manual_val);
        })
    });

    // 2. Xopsyml scope! (Zero-allocation declarative extraction)
    group.bench_function("Xopsyml scope!", |b| {
        b.iter(|| {
            let mut scope_val = String::new();
            scope!(doc, {
                dataset: [
                    ..,
                    {
                        payload: {
                            target: true,
                            value: ?val,
                            secret_key: ?secret
                        }
                    }
                ]
            } => {
                scope_val = val.as_str().unwrap().to_string();
                black_box(secret);
            });
            black_box(scope_val);
        })
    });

    // 3. Xopsyml focus! (Destructive mutation)
    group.bench_function("Xopsyml focus!", |b| {
        b.iter(|| {
            focus!(doc, {
                dataset: [
                    ..,
                    {
                        payload: {
                            target: true,
                            value: ?val_mut,
                            secret_key: ?secret_mut
                        }
                    }
                ]
            } => {
                // Perform an idempotent mutation so it's safe across multiple benchmark iterations
                *val_mut = Value::String("LIMIT_BROKEN".into());
                *secret_mut = Value::String("REVEALED".into());
                black_box(val_mut);
            });
        })
    });

    group.finish();
}

criterion_group!(benches, bench_extreme_limits);
criterion_main!(benches);
