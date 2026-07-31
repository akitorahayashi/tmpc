use tmpc::context_files::resolve_validated_context_path;

#[test]
fn resolves_alias_dynamic_and_pending_paths() {
    assert_eq!(resolve_validated_context_path("tk").unwrap().to_string(), "tasks.md");
    assert_eq!(resolve_validated_context_path("tk2").unwrap().to_string(), "tasks/tasks2.md");
    assert_eq!(resolve_validated_context_path("pd-tk").unwrap().to_string(), "pending/tasks.md");
    assert_eq!(resolve_validated_context_path("docs/spec").unwrap().to_string(), "docs/spec.md");
}

#[test]
fn validation_rejects_traversal() {
    assert!(resolve_validated_context_path("../etc/passwd").is_err());
}
