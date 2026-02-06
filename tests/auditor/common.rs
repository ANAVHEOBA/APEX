// In integration tests, 'crate' refers to the library being tested, but here we are in a submodule of the test crate.
// The structure is: tests/auditor_integration.rs (root of test binary) -> mod auditor -> mod common.
// BUT 'tests/common.rs' is NOT automatically available unless we declare it.
// The root 'auditor_integration.rs' declares `mod common` (referring to `tests/auditor/common.rs`).
// We actually want the shared `tests/common.rs` (which defines spawn_app).
// We should re-structure: `auditor_integration.rs` should stick to importing `crate::common` IF `common.rs` was a lib, but it's not.
// Standard pattern: `tests/common/mod.rs` or `tests/common.rs` included in each test file.

// In `auditor_integration.rs`, we did `#[path = "auditor/common.rs"] mod common;`. This SHADOWS expected shared common.
// We need to fix `auditor_integration.rs` to include the shared setup properly.

// Let's assume `auditor_integration.rs` will look like:
// mod common; // This looks for tests/common.rs if in root, or local.
// We want to use the same common verification logic as `scout_integration.rs`.

// Best fix:
// In `auditor_integration.rs`:
// #[path = "common.rs"] mod global_common; 
// use global_common::*;
