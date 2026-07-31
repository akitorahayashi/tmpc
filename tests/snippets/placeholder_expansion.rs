use crate::harness::TestContext;
use predicates::prelude::*;
use std::fs;

#[test]
fn copy_expands_workspace_placeholders() {
    let ctx = TestContext::new();
    ctx.write_snippet("w/wc.md", "header\n{{.tmp/info.md}}\nfooter\n");
    let clipboard = ctx.clipboard_file("clipboard.txt");

    let tmp_dir = ctx.work_dir().join(".tmp");
    fs::create_dir_all(&tmp_dir).unwrap();
    fs::write(tmp_dir.join("info.md"), "dynamic info").unwrap();

    ctx.cli()
        .args(["copy", "wc"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Copied 'wc'"));

    let copied = fs::read_to_string(clipboard).unwrap();
    assert!(copied.contains("dynamic info"));
}
