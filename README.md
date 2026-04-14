# Xopsyml 🩺📄

**The Diagnostic Prism for YAML in Rust.**

> *"Don't parse. Recognize."*

Xopsyml is a high-performance, structural pattern-matching DSL designed to perform instant diagnostics and surgical mutations on `serde_yaml::Value`. 

Standard Rust pattern matching struggles with the dynamic, nested nature of YAML, often resulting in "Option Hell" or triggering strict borrow checker errors (E0499/E0502) when attempting to extract multiple mutable references. Xopsyml solves this through a breakthrough **Two-Phase Pointer-Relay Architecture**, allowing you to describe the expected shape and extract variables in a single, declarative breath with **zero-allocation** and **zero runtime borrow-checking overhead**.

## ⚡ Features

* **Zero-Allocation Traversal:** Traverses massive YAML trees using raw pointer offsets and stack-based string comparisons. No temporary `Value` allocation on the heap.
* **Lexical CPS (Continuation-Passing Style):** Capture inner variables cleanly with `?var` syntax, making them instantly available in your success block.
* **Strict E0499/E0502 Evasion:** Extract multiple mutable references from deep within a YAML structure simultaneously. 
* **1 focus! = 1 Root Node:** Guarantees safe multi-mutable extraction within a single structural region.
* **Flat AST (O(N) Compilation):** Macro expansion is strictly linear. Deeply nested YAML shapes will not bloat your compile times.

## 📐 Shape Language Specification

Xopsyml uses a highly intuitive, YAML-like syntax to define the "Shape" you want to match. 

### Key Patterns
* `literal`: Strict equality match (e.g., `10`, `"worker"`).
* `ident`: Flexible scalar match. Accepts YAML's ambiguous scalars (`yes`, `no`, `on`, `off`, numeric-like strings) and stringified idents automatically.
* `true` / `false` / `null`: Flexible scalar match. Handles boolean/null types and their stringified YAML equivalents automatically.
* `{ ... }`: Object (Mapping) shape match.
* `?var`: Wildcard capture. Binds the matching `&Value` (or `&mut Value`) to the variable `var` in the current scope.
* `_`: Pure wildcard. Matches anything, no capture.

### Array Patterns
* `[ pat1, pat2 ]`: Exact position match.
* `[ .., pat ]`: Prefix-skip match. Scans linearly until `pat` is found.
* `[ .. ]`: Arbitrary sequence match (Prefix match for arrays).
* `[]`: Empty array match.

### Map Patterns
* `{ key1: pat1, key2: pat2 }`: Partial match. Succeeds if the map contains these keys matching the respective patterns. Other keys are ignored.
* `{}`: Empty map or prefix match.

### Semantics
* **Silent Mismatch:** If a Shape does not match (missing keys, type mismatch, array out of bounds), `scope!` and `focus!` silently fail and bypass the `$ok` block.
* **1 `focus!` = 1 Root Node:** You can extract multiple mutable references within the same node hierarchy, but you cannot extract mutable references from completely divergent branches in a single `focus!` macro.

## 🔨 Usage

### 1. `scope!` (Immutable Diagnostic)
Find and extract data from deeply nested structures without boilerplate.

```rust
use serde_yaml::{Value, from_str};
use xopsyml::scope;

let yaml = r#"
spec:
  template:
    containers:
      - name: proxy
        active: true
        port: 8080
"#;
let mut doc: Value = from_str(yaml).unwrap();

let mut active_port = 0;
scope!(doc, {
    spec: {
        template: {
            containers: [
                .., // Skip items until match
                { 
                    name: "proxy",
                    active: true,
                    port: ?port_val // Capture!
                }
            ]
        }
    }
} => {
    active_port = port_val.as_i64().unwrap();
});
```

### 2. `focus!` (Mutable Surgery)
Locate a specific node and mutate it. Mutation overhead is structurally identical to immutable reads.

```rust
use serde_yaml::{Value, from_str};
use xopsyml::focus;

let yaml = r#"
clusters:
  - region: "us-east"
    nodes:
      - role: "worker"
        id: "us-east-worker-01"
"#;
let mut doc: Value = from_str(yaml).unwrap();

focus!(doc, {
    clusters: [
        ..,
        {
            region: "us-east",
            nodes: [
                ..,
                { role: "worker", id: ?node_id } // Capture mutable ref
            ]
        }
    ]
} => {
    *node_id = Value::String("us-east-worker-02".into()); // Mutate directly
});
```

## 🧠 Architecture: Two-Phase Pointer-Relay

Xopsyml achieves its speed and bypasses the borrow checker via a unique two-phase expansion.

```text
┌──────────────────────────────────┐
│ Phase 1: eval_pat!               │ ← Pure boolean evaluation
│ (No variable binding)            │ ← AST remains completely flat
└────────────────┬─────────────────┘
                 │ Match == true
                 ▼
        [ Raw Pointer Relay ]        
                 │
                 ▼
┌──────────────────────────────────┐
│ Phase 2: bind_pat!               │ ← Unsafe materialization (&mut)
│ (Absolute success assumed)       │ ← ?var bindings are instantiated
└────────────────┬─────────────────┘
                 │
                 ▼
        [ User's $ok Block ]         ← Executed exactly once
```

*Raw Pointer Relay breaks the iterator borrow lock by storing only `*mut Value` during traversal, materializing `&mut Value` only after the loop ends.*

## 🚀 Benchmarks

Xopsyml is not just a syntactic sugar; it is heavily optimized for zero-allocation structural queries. It performs at the exact same speed as highly-optimized, hand-written boilerplate, even at extreme scales.

**1. Massive Array (100,000 items)**
* Manual Traversal (Optimized `if let`): `30.15ms`
* Xopsyml `scope!`: **`21.93ms`** *(Faster due to stack-based zero-allocation comparisons)*
* Xopsyml `focus!`: **`21.69ms`**

**2. Extreme Deep Nesting (1,000,000 items)**
* Manual Traversal: `~500ms`
* Xopsyml `scope!`: `~507ms`
* Xopsyml `focus!`: `~507ms`

*Both `scope!` and `focus!` maintain perfect O(N) scaling, even at 1,000,000 elements.*

## 🔒 Safety & Guarantees

* **100% Safe Public API:** All public macros (`scope!`, `focus!`) expose a safe interface to the user.
* **Encapsulated Unsafe:** Unsafe code is fully encapsulated inside the binding phase and guarded by strict internal invariants.
* **Zero Allocation:** No heap allocations are performed during traversal or matching.
* **No User-Triggered Panics:** A `Trust boundary violated` panic indicates an internal macro bug, never a user error or bad YAML data.

## License

This project is licensed under either of

* Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or [http://www.apache.org/licenses/LICENSE-2.0](http://www.apache.org/licenses/LICENSE-2.0))
* MIT license ([LICENSE-MIT](LICENSE-MIT) or [http://opensource.org/licenses/MIT](http://opensource.org/licenses/MIT))

at your option.

