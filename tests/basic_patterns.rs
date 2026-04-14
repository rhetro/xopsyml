#[cfg(test)]
mod tests {
    use serde_yaml::{from_str, Value};
    use xopsyml::prelude::*;

    // =================================================================
    // 1. Basic Matching: Scalars and Arrays
    // =================================================================
    #[test]
    fn test_basic_scalar_and_array_matching() {
        let yaml = r#"
        status: 404
        active: true
        tags: ["error", "critical", "system"]
        "#;
        let doc: Value = from_str(yaml).unwrap();

        // Success: Exact shape match and variable capture
        let mut matched = false;
        scope!(doc, {
            status: 404,        // Match numeric scalar
            active: true,       // Match boolean scalar
            tags: ["error", ?tag2, ..] // Array prefix match and capture
        } => {
            matched = true;
            assert_eq!(tag2.as_str().unwrap(), "critical");
        });
        assert!(matched, "The basic shape should match the document.");

        // Failure: Verify silent failure (no panic)
        let mut failed = false;
        scope!(doc, {
            status: 200 // Should fail since status is 404
        } => {
            failed = true;
        });
        assert!(!failed, "The block should not execute on mismatch.");
    }

    // =================================================================
    // 2. YAML Specifics: Complex Key (Shape-to-Shape) Matching
    // =================================================================
    #[test]
    fn test_yaml_complex_key_diagnostics() {
        // Test handling of YAML's complex keys (objects as keys)
        let yaml = r#"
        ? role: admin
          region: tokyo
        : access: granted
          level: 99

        ? role: guest
          region: osaka
        : access: denied
        "#;
        let doc: Value = from_str(yaml).unwrap();

        let mut matched = false;
        scope!(doc, {
            // Key Shape : Value Shape
            { "role": "admin" }: {
                access: ?access_status,
                level: 99
            }
        } => {
            matched = true;
            assert_eq!(access_status.as_str().unwrap(), "granted");
        });

        assert!(
            matched,
            "Failed to match complex YAML keys using Shape-to-Shape."
        );
    }

    // =================================================================
    // 3. Focus Surgery: Mutable Reference Extraction
    // =================================================================
    #[test]
    fn test_focus_mutable_surgery() {
        let yaml = r#"
        servers:
          - id: 1
            config: { port: 80, active: false }
          - id: 2
            config: { port: 443, active: true }
        "#;
        let mut doc: Value = from_str(yaml).unwrap();

        // Extract a mutable reference (&mut Value) from a targeted node
        let mut operated = false;
        focus!(doc, {
            servers: [
                ..,
                {
                    id: 2,
                    config: ?target_config
                }
            ]
        } => {
            operated = true;

            // Direct mutation within the focus scope
            if let Some(map) = target_config.as_mapping_mut() {
                map.insert(Value::String("port".into()), Value::Number(8443.into()));
                map.insert(Value::String("protocol".into()), Value::String("https".into()));
            }
        });

        assert!(operated, "focus! failed to extract the mutable reference.");

        // Verification: Check if the mutation was applied correctly
        let mut verified = false;
        scope!(doc, {
            servers: [
                ..,
                { id: 2, config: { port: 8443, protocol: "https" } }
            ]
        } => {
            verified = true;
        });

        assert!(
            verified,
            "The surgical mutation was not found in the document."
        );
    }
}
