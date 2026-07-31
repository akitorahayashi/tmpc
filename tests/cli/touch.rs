use crate::harness::TestContext;
use predicates::prelude::*;
use std::fs;

#[test]
fn touch_creates_context_files() {
    let ctx = TestContext::new();
    ctx.setup_clipboard("test content");

    ctx.cli()
        .arg("touch")
        .arg("tk")
        .assert()
        .success()
        .stdout(predicate::str::contains("✅ Context file created"));

    ctx.cli().args(["cat", "tk"]).assert().success().stdout(predicate::eq("test content"));
}

#[test]
fn touch_force_overwrites() {
    let ctx = TestContext::new();
    let tasks_md = ctx.work_dir().join(".tmp/tasks.md");
    fs::create_dir_all(tasks_md.parent().unwrap()).unwrap();
    fs::write(&tasks_md, "original content").unwrap();

    let clipboard_content = "new clipboard content";
    ctx.setup_clipboard(clipboard_content);

    ctx.cli()
        .arg("t")
        .arg("tk")
        .arg("-f")
        .assert()
        .success()
        .stdout(predicate::str::contains("✅ Context file overwritten"));

    ctx.cli().args(["cat", "tk"]).assert().success().stdout(predicate::eq("new clipboard content"));
}

#[test]
fn touch_paste_failure_leaves_no_file_and_retry_succeeds() {
    let ctx = TestContext::new();
    // A clipboard whose paste command cannot run, so `touch` fails while pasting.
    ctx.set_env("TMPC_COPY_CMD", "tc_missing_clipboard_cmd_9z7q");
    ctx.set_env("TMPC_PASTE_CMD", "tc_missing_clipboard_cmd_9z7q");

    ctx.cli().args(["touch", "tk"]).assert().failure();
    assert!(!ctx.work_dir().join(".tmp/tasks.md").exists());

    // A working clipboard takes precedence (TMPC_CLIPBOARD_FILE is resolved first),
    // and the retry creates the file rather than reporting it as already existing.
    ctx.setup_clipboard("recovered content");
    ctx.cli()
        .args(["touch", "tk"])
        .assert()
        .success()
        .stdout(predicate::str::contains("✅ Context file created"));

    ctx.cli().args(["cat", "tk"]).assert().success().stdout(predicate::eq("recovered content"));
}
