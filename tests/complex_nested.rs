use serde_yaml::{from_str, Value};
use xopsyml::{focus, scope};

// =====================================================================
// 1. Deep Nesting Traversal and Mutation
// =====================================================================
#[test]
fn test_deep_nesting_traversal_and_mutation() {
    let yaml = r#"
    spec:
      template:
        metadata:
          labels:
            app: my-backend
            tier: api
        spec:
          containers:
            - name: proxy
            - name: backend
              resources:
                limits:
                  cpu: "500m"
                  memory: "512Mi"
    "#;
    let mut doc: Value = from_str(yaml).unwrap();

    // Extraction from deep nesting using scope!
    let mut extracted_cpu = String::new();
    scope!(doc, {
        spec: {
            template: {
                spec: {
                    containers: [
                        .., // Skip intermediate containers
                        {
                            name: "backend",
                            resources: {
                                limits: {
                                    cpu: ?cpu_val
                                }
                            }
                        }
                    ]
                }
            }
        }
    } => {
        extracted_cpu = cpu_val.as_str().unwrap().to_string();
    });
    assert_eq!(extracted_cpu, "500m");

    // Surgery on deep nesting using focus! (Proof that E0499/E0502 do not occur)
    let mut mutated = false;
    focus!(doc, {
        spec: {
            template: {
                spec: {
                    containers: [
                        ..,
                        {
                            name: "backend",
                            resources: {
                                limits: {
                                    memory: ?mem_val
                                }
                            }
                        }
                    ]
                }
            }
        }
    } => {
        *mem_val = Value::String("1Gi".into());
        mutated = true;
    });

    assert!(mutated);
    // Verify the mutation
    let mem_check = doc
        .get("spec")
        .unwrap()
        .get("template")
        .unwrap()
        .get("spec")
        .unwrap()
        .get("containers")
        .unwrap()
        .as_sequence()
        .unwrap()[1]
        .get("resources")
        .unwrap()
        .get("limits")
        .unwrap()
        .get("memory")
        .unwrap()
        .as_str()
        .unwrap();
    assert_eq!(mem_check, "1Gi");
}

// =====================================================================
// 2. Multi-Variable Capture
// =====================================================================
#[test]
fn test_multi_variable_capture_in_same_node() {
    // Test extracting multiple ?var from the same parent node.
    // In the old architecture, this was blocked by closure boundaries, and doing it manually results in E0499.
    let yaml = r#"
    server:
      host: "127.0.0.1"
      port: 8080
      protocol: "https"
      tls: true
    "#;
    let mut doc: Value = from_str(yaml).unwrap();

    // Read (scope!)
    let mut host_str = String::new();
    let mut port_num = 0;
    scope!(doc, {
        server: {
            tls: true,     // Used as a condition
            host: ?h_val,  // Capture 1
            port: ?p_val   // Capture 2
        }
    } => {
        host_str = h_val.as_str().unwrap().to_string();
        port_num = p_val.as_i64().unwrap();
    });
    assert_eq!(host_str, "127.0.0.1");
    assert_eq!(port_num, 8080);

    // Mutate (focus!)
    let mut success = false;
    focus!(doc, {
        server: {
            host: ?h_mut,
            port: ?p_mut
        }
    } => {
        *h_mut = Value::String("0.0.0.0".into());
        *p_mut = Value::Number(443.into());
        success = true;
    });
    assert!(success);
    assert_eq!(doc["server"]["host"].as_str().unwrap(), "0.0.0.0");
    assert_eq!(doc["server"]["port"].as_i64().unwrap(), 443);
}

// =====================================================================
// 3. Complex Interleaving of Arrays and Objects
// =====================================================================
#[test]
fn test_complex_interleaved_arrays_and_objects() {
    let yaml = r#"
    clusters:
      - region: "eu-west"
        nodes:
          - id: "eu-node-1"
            roles: ["worker"]
      - region: "us-east"
        nodes:
          - id: "us-node-1"
            roles: ["worker"]
          - id: "us-node-2"
            roles: ["control-plane", "etcd"]
    "#;
    let mut doc: Value = from_str(yaml).unwrap();

    // Within the clusters in the "us-east" region,
    // extract and mutate the ID of the node with the "control-plane" role.
    let mut target_id_mutated = false;

    focus!(doc, {
        clusters: [
            ..,
            {
                region: "us-east",
                nodes: [
                    ..,
                    {
                        roles: [ .., "control-plane" ], // Array inside an array
                        id: ?node_id
                    }
                ]
            }
        ]
    } => {
        assert_eq!(node_id.as_str().unwrap(), "us-node-2");
        *node_id = Value::String("us-master-1".into());
        target_id_mutated = true;
    });

    assert!(target_id_mutated);
    assert_eq!(
        doc["clusters"][1]["nodes"][1]["id"].as_str().unwrap(),
        "us-master-1"
    );
}
