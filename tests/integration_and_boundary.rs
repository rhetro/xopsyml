use serde_yaml::from_str;
use xopsyml::prelude::*;

// =============================================================================
// 1. Integration Tests
// =============================================================================

#[test]
fn test_integration_complex_manifest_routing() {
    let yaml = r#"
    apiVersion: apps/v1
    kind: Deployment
    metadata:
      name: backend-service
      labels:
        app: backend
        tier: api
    spec:
      replicas: 3
      template:
        spec:
          containers:
            - name: proxy
              image: nginx:latest
              ports: [{ containerPort: 80 }]
            - name: app
              image: myapp:v1.2
              env:
                - name: DB_HOST
                  value: "localhost"
                - name: ENABLE_CACHE
                  value: true
              ports: [{ containerPort: 8080 }]
    "#;
    let mut doc: Value = from_str(yaml).unwrap();

    // --- Phase 1: Diagnostic Check ---
    let mut is_cache_enabled = false;
    scope!(doc, {
        spec: {
            template: {
                spec: {
                    containers: [
                        .., // Skip proxy
                        {
                            name: "app",
                            env: [
                                ..,
                                { name: "ENABLE_CACHE", value: true }
                            ]
                        }
                    ]
                }
            }
        }
    } => {
        is_cache_enabled = true;
    });
    assert!(
        is_cache_enabled,
        "Failed to deeply route and recognize the target context."
    );

    // --- Phase 2: Surgical Mutation via CPS ---
    // Safe Rust prevents acquiring multiple `&mut` references from the same tree
    // simultaneously. We perform two clean, isolated surgical incisions.

    let mut image_surgery_success = false;
    focus!(doc, {
        spec: {
            template: {
                spec: {
                    containers: [
                        ..,
                        { name: "app", image: ?app_image }
                    ]
                }
            }
        }
    } => {
        image_surgery_success = true;
        *app_image = Value::String("myapp:v2.0".into());
    });
    assert!(
        image_surgery_success,
        "Focus failed to extract app image reference."
    );

    let mut replica_surgery_success = false;
    focus!(doc, {
        spec: {
            replicas: ?replicas_ref
        }
    } => {
        replica_surgery_success = true;
        *replicas_ref = Value::Number(5.into());
    });
    assert!(
        replica_surgery_success,
        "Focus failed to extract replicas reference."
    );

    // --- Phase 3: Post-Op Verification ---
    let mut verification = false;
    scope!(doc, {
        spec: {
            replicas: 5,
            template: {
                spec: {
                    containers: [
                        ..,
                        { name: "app", image: "myapp:v2.0" }
                    ]
                }
            }
        }
    } => {
        verification = true;
    });
    assert!(verification, "The surgery did not persist correctly.");
}

// =============================================================================
// 2. Boundary & Edge Case Tests
// =============================================================================

#[test]
fn test_boundary_ident_semantics() {
    let yaml = r#"
    str_true: "true"
    bool_true: true
    str_null: "null"
    real_null: null
    bare_word: active
    "#;
    let doc: Value = from_str(yaml).unwrap();

    let mut matched = false;
    scope!(doc, {
        str_true: true,
        bool_true: true,
        str_null: null,
        real_null: null,
        bare_word: active
    } => {
        matched = true;
    });

    assert!(
        matched,
        "Ident semantics failed. It should flexibly match string, bool, and null."
    );
}

#[test]
fn test_boundary_type_mismatch_silent_fail() {
    let yaml = r#"
    target: "I am a string, not an object"
    arr: [1, 2]
    "#;
    let doc: Value = from_str(yaml).unwrap();

    let mut failed_safely = true;

    scope!(doc, {
        target: { inner: ?val }
    } => {
        failed_safely = false;
    });

    scope!(doc, {
        arr: { key: ?val }
    } => {
        failed_safely = false;
    });

    assert!(
        failed_safely,
        "Type mismatch should silently fail, not execute the block or panic."
    );
}

#[test]
fn test_boundary_empty_shapes() {
    let yaml = r#"
    empty_obj: {}
    empty_arr: []
    "#;
    let doc: Value = from_str(yaml).unwrap();

    let mut obj_matched = false;
    scope!(doc, { empty_obj: {} } => { obj_matched = true; });
    assert!(obj_matched, "Failed to match empty object shape.");

    let mut arr_matched = false;
    scope!(doc, { empty_arr: [] } => { arr_matched = true; });
    assert!(arr_matched, "Failed to match empty array shape.");
}

#[test]
fn test_boundary_greedy_array_scan() {
    let yaml = r#"
    logs:
      - level: info
        msg: "Started"
      - level: error
        msg: "Timeout"
      - level: error
        msg: "Crash"
    "#;
    let mut doc: Value = from_str(yaml).unwrap();

    let mut first_error_msg = String::new();

    focus!(doc, {
        logs: [
            ..,
            { level: error, msg: ?msg }
        ]
    } => {
        first_error_msg = msg.as_str().unwrap().to_string();
        *msg = Value::String("Resolved".into());
    });

    assert_eq!(
        first_error_msg, "Timeout",
        "Greedy match should capture the FIRST matching element."
    );
    assert_eq!(doc["logs"][2]["msg"].as_str().unwrap(), "Crash");
}

#[test]
fn test_boundary_array_out_of_bounds() {
    let yaml = r#"
    items: [10, 20]
    "#;
    let doc: Value = from_str(yaml).unwrap();

    let mut executed = false;
    scope!(doc, {
        items: [10, 20, ?out_of_bounds]
    } => {
        executed = true;
    });

    assert!(!executed, "Out of bounds array match should silently fail.");
}
