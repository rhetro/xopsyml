// Execution command:
// cargo +nightly miri test --test miri_soundness
// MIRIFLAGS="-Zmiri-tree-borrows" cargo +nightly miri test --test miri_soundness

use serde_yaml::{Mapping, Sequence, Value};
use xopsyml::{focus, scope};

fn make_map(entries: Vec<(&str, Value)>) -> Value {
    let mut m = Mapping::new();
    for (k, v) in entries {
        m.insert(Value::String(k.into()), v);
    }
    Value::Mapping(m)
}

#[test]
fn miri_focus_multi_mut_same_mapping() {
    let mut doc = make_map(vec![(
        "server",
        make_map(vec![
            ("host", Value::String("127.0.0.1".into())),
            ("port", Value::Number(8080.into())),
            ("tls", Value::Bool(true)),
            ("mode", Value::String("prod".into())),
        ]),
    )]);

    focus!(doc, {
        server: {
            tls: true,
            host: ?h,
            port: ?p,
            mode: ?m
        }
    } => {
        *h = Value::String("0.0.0.0".into());
        *p = Value::Number(443.into());
        *m = Value::String("strict".into());
        // Cross-read after mutation to ensure all `&mut` tags remain valid under Miri
        assert_eq!(h.as_str(), Some("0.0.0.0"));
        assert_eq!(p.as_i64(), Some(443));
        assert_eq!(m.as_str(), Some("strict"));
    });

    assert_eq!(doc["server"]["host"], Value::String("0.0.0.0".into()));
    assert_eq!(doc["server"]["port"], Value::Number(443.into()));
    assert_eq!(doc["server"]["mode"], Value::String("strict".into()));
}

#[test]
fn miri_focus_multi_mut_same_sequence_exact_and_skip() {
    let mut doc = make_map(vec![(
        "nodes",
        Value::Sequence(vec![
            make_map(vec![
                ("id", Value::Number(1.into())),
                ("v", Value::Number(10.into())),
            ]),
            make_map(vec![
                ("id", Value::Number(2.into())),
                ("v", Value::Number(20.into())),
            ]),
            make_map(vec![
                ("id", Value::Number(3.into())),
                ("v", Value::Number(30.into())),
            ]),
        ]),
    )]);

    // Exact positional multi-mut
    focus!(doc, {
        nodes: [
            { id: 1, v: ?v0 },
            { id: 2, v: ?v1 }
        ]
    } => {
        *v0 = Value::Number(100.into());
        *v1 = Value::Number(200.into());
        assert_eq!(v0.as_i64(), Some(100));
        assert_eq!(v1.as_i64(), Some(200));
    });

    // Skip-search multi-mut (`.., pat, .., pat`)
    focus!(doc, {
        nodes: [
            ..,
            { id: 1, v: ?first },
            ..,
            { id: 3, v: ?last }
        ]
    } => {
        *first = Value::Number(111.into());
        *last = Value::Number(333.into());
        assert_eq!(first.as_i64(), Some(111));
        assert_eq!(last.as_i64(), Some(333));
    });

    assert_eq!(doc["nodes"][0]["v"], Value::Number(111.into()));
    assert_eq!(doc["nodes"][1]["v"], Value::Number(200.into()));
    assert_eq!(doc["nodes"][2]["v"], Value::Number(333.into()));
}

#[test]
fn miri_focus_nested_map_and_sequence_multi_mut() {
    let mut doc = make_map(vec![
        (
            "a",
            make_map(vec![
                ("x", Value::Number(1.into())),
                ("y", Value::Number(2.into())),
            ]),
        ),
        (
            "b",
            Value::Sequence(vec![Value::Number(3.into()), Value::Number(4.into())]),
        ),
    ]);

    focus!(doc, {
        a: { x: ?x, y: ?y },
        b: [ ?z, ?w ]
    } => {
        *x = Value::Number(10.into());
        *y = Value::Number(20.into());
        *z = Value::Number(30.into());
        *w = Value::Number(40.into());
        assert_eq!(x.as_i64(), Some(10));
        assert_eq!(y.as_i64(), Some(20));
        assert_eq!(z.as_i64(), Some(30));
        assert_eq!(w.as_i64(), Some(40));
    });
}

#[test]
#[should_panic(expected = "Aliasing Error")]
fn miri_focus_duplicate_key_panics_instead_of_ub() {
    let mut doc = make_map(vec![("host", Value::String("127.0.0.1".into()))]);

    focus!(doc, {
        host: ?a,
        host: ?b
    } => {
        *a = Value::String("a".into());
        *b = Value::String("b".into());
    });
}

#[test]
#[should_panic(expected = "Aliasing Error")]
fn miri_focus_duplicate_nested_key_panics_instead_of_ub() {
    let mut doc = make_map(vec![(
        "a",
        make_map(vec![
            ("x", Value::Number(1.into())),
            ("y", Value::Number(2.into())),
        ]),
    )]);

    focus!(doc, {
        a: { x: ?p },
        a: { y: ?q }
    } => {
        *p = Value::Number(10.into());
        *q = Value::Number(20.into());
    });
}

#[test]
fn miri_empty_array_pattern_is_strict() {
    let doc = make_map(vec![
        ("empty", Value::Sequence(Sequence::new())),
        (
            "non_empty",
            Value::Sequence(vec![Value::Number(1.into()), Value::Number(2.into())]),
        ),
    ]);

    let mut matched_empty = false;
    scope!(doc, { empty: [] } => { matched_empty = true; });
    assert!(matched_empty);

    let mut matched_non_empty_as_empty = false;
    scope!(doc, { non_empty: [] } => { matched_non_empty_as_empty = true; });
    assert!(
        !matched_non_empty_as_empty,
        "`[]` must not match non-empty sequence [1, 2]"
    );

    let mut matched_non_empty_as_any = false;
    scope!(doc, { non_empty: [..] } => { matched_non_empty_as_any = true; });
    assert!(matched_non_empty_as_any, "`[..]` must match any sequence");
}
