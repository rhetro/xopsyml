# xopsyml

`xopsyml` is a declarative structural pattern matching DSL (`macro_rules!`-only) for inspecting and mutating `serde_yaml::Value` trees in Rust with zero heap allocation during traversal.

Standard Rust pattern matching struggles with dynamic, nested YAML—often devolving into nested `if let` chains or borrow-checker conflicts (`E0499`/`E0502`) when extracting multiple mutable references from the same container. `xopsyml` resolves this via a **Two-Phase Evaluation & Disjoint Pointer-Relay Architecture**, supporting multi-`&mut` extraction, YAML complex keys, and linear skip-search (`[.., pat]`) with flat `O(N)` macro expansion.

> **Relationship to `xopsy`:** Unlike [`xopsy`](https://github.com/rhetro/xopsy) (a pure-safe CPS JSON matcher for single-target mutable focus), `xopsyml` targets YAML's dynamic `Mapping`/`Sequence` model with arbitrary skip-search (`[.., pat]`) and safe simultaneous multi-`&mut` extraction from a single container.

## Design Philosophy & Architecture

```text
Phase 1: __xopsyml_eval_pat!   -> Pure boolean validation (immutable borrow, flat AST)
              │
              ▼  (match == true)
Phase 2: scope!  -> 100% safe Rust immutable binding (`&Value`)
         focus!  -> Two-Stage Disjoint Pointer-Relay:
                    Stage 1: Single container borrow collects all target pointers/indices
                             + strict non-aliasing verification (fail-fast panic on duplicate key)
                    Stage 2: Batch `&mut Value` materialization with zero parent re-borrowing
```

* **Zero Allocation Traversal:** All intermediate pointer/index collection uses compile-time-sized stack arrays (`[*mut Value; N]` / `[usize; N]`), performing zero heap allocations.
* **100% Safe `scope!`:** Immutable matching (`scope!`) contains zero `unsafe` blocks.
* **Miri-Sound `focus!`:** Mutable matching (`focus!`) acquires each parent container's mutable borrow once (`Mapping::iter_mut()` / `Vec::as_mut_ptr()`), enforces strict non-aliasing across all captured targets, and materializes disjoint `&mut Value` bindings without ever re-borrowing the parent—eliminating aliasing UB and Stacked/Tree Borrows provenance invalidation.

## Installation

Add `xopsyml` and `serde_yaml` to your `Cargo.toml`:

```toml
[dependencies]
xopsyml = "0.1.1"
serde_yaml = "0.9"
```

## Shape Language Specification

### Scalar & Wildcard Patterns

* `literal`: Strict equality check (e.g., `10`, `"worker"`).
* `ident`: Flexible scalar match against the stringified identifier (e.g., `active`, `error`).
* `true` / `false` / `null`: Matches native YAML bool/null values as well as their stringified equivalents (`"true"`, `"false"`, `"null"`).
* `?var`: Wildcard capture—binds `&Value` (`scope!`) or `&mut Value` (`focus!`) to `var`.
* `_`: Pure wildcard (matches any value without capturing).

### Sequence (Array) Patterns

* `[]`: **Strict empty sequence match** (`seq.is_empty()`). Does **not** match non-empty sequences.
* `[ .. ]`: **Arbitrary sequence match** (matches any sequence, including empty).
* `[ pat1, pat2 ]`: **Prefix positional match** (matches elements at indices `0`, `1`, ...; trailing elements are ignored).
* `[ .., pat ]`: **Skip-search match** (linearly scans forward for the first element matching `pat` and any remaining sub-patterns; trailing elements after the final matched pattern are ignored).

### Mapping Patterns

* `{ key1: pat1, key2: pat2 }`: **Partial mapping match** (succeeds if the mapping contains entries matching each key/value pattern; additional keys are ignored). Supports YAML complex keys (e.g., `{ { "role": "admin" }: { level: 99 } }`).
* `{}`: Matches any mapping.

### Semantics & Safety Contracts

- **Silent Mismatch:** If a shape does not match, `scope!` and `focus!` silently skip the `=> { ... }` block without panicking.
* **Fail-Fast Aliasing Guard (`focus!`):** Attempting to match the same mapping entry twice within a single `focus!` mapping pattern (e.g., `{ host: ?a, host: ?b }` or `{ a: { x: ?p }, a: { y: ?q } }`) panics immediately with `Xopsyml Aliasing Error` rather than producing aliased `&mut Value` references.

## Usage

### 1. `scope!` (Immutable Diagnostic)

```rust
use serde_yaml::{from_str, Value};
use xopsyml::scope;

let yaml = r#"
spec:
  template:
    containers:
      - name: proxy
        active: true
        port: 8080
"#;
let doc: Value = from_str(yaml).unwrap();

let mut active_port = 0;
scope!(doc, {
    spec: {
        template: {
            containers: [
                ..,
                {
                    name: "proxy",
                    active: true,
                    port: ?port_val
                }
            ]
        }
    }
} => {
    active_port = port_val.as_i64().unwrap();
});

assert_eq!(active_port, 8080);
```

### 2. `focus!` (Multi-Mutable Surgery)

```rust
use serde_yaml::{from_str, Value};
use xopsyml::focus;

let yaml = r#"
clusters:
  - region: "us-east"
    nodes:
      - role: "worker"
        id: "us-east-worker-01"
        weight: 10
"#;
let mut doc: Value = from_str(yaml).unwrap();

focus!(doc, {
    clusters: [
        ..,
        {
            region: "us-east",
            nodes: [
                ..,
                { role: "worker", id: ?node_id, weight: ?weight }
            ]
        }
    ]
} => {
    *node_id = Value::String("us-east-worker-02".into());
    *weight = Value::Number(20.into());
});

assert_eq!(doc["clusters"][0]["nodes"][0]["id"], Value::String("us-east-worker-02".into()));
assert_eq!(doc["clusters"][0]["nodes"][0]["weight"], Value::Number(20.into()));
```

## Benchmarks

Measured on AMD Ryzen 5 7430U (6C/12T, 16GB DDR4-3200):

* **100,000-Item Sequence (`cargo test --release --test performance -- --nocapture`):**
  * Manual Traversal: `19.09 ms`
  * `scope!`: `19.78 ms`
  * `focus!`: **`18.53 ms`**
* **1,000,000-Item Nested Sequence (`cargo bench`, Criterion, `sample_size = 10`):**
  * Manual Traversal: `344.25 ms`
  * `scope!`: `445.47 ms`
  * `focus!`: `412.13 ms`

*Note: In `extreme_benchmark`, `scope!` and `focus!` evaluate and bind two target fields (`value` and `secret_key`) across two phases (pure evaluation + disjoint binding) with zero heap allocations, maintaining strict `O(N)` scaling.*

## Safety & Verification

* **100% Safe Public API:** `scope!` contains zero `unsafe` blocks; `focus!` encapsulates all pointer materialization behind single-borrow disjoint collection and runtime alias checks.
* **Miri Verified:** Multi-mutable mapping/sequence extraction, nested captures, duplicate-key aliasing panics, and strict `[]` matching are verified under Miri (`Stacked Borrows` and `Tree Borrows`).

## License

This project is licensed under either of

* Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or [http://www.apache.org/licenses/LICENSE-2.0](http://www.apache.org/licenses/LICENSE-2.0))
* MIT license ([LICENSE-MIT](LICENSE-MIT) or [http://opensource.org/licenses/MIT](http://opensource.org/licenses/MIT))

at your option.
