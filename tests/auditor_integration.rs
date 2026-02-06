// We use the shared common setup from scout/common.rs since it has spawn_app
#[path = "scout/common.rs"] mod common_utils;

// Define specific test submodules
#[path = "auditor/audit_success.rs"] mod audit_success;
#[path = "auditor/audit_failure.rs"] mod audit_failure;
