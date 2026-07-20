use crate::harness::{install_sample_catalog, TestContext};
use predicates::prelude::*;

#[test]
fn list_command_prints_snippets() {
    let ctx = TestContext::new();
    install_sample_catalog(&ctx);

    ctx.cli()
        .arg("list")
        .assert()
        .success()
        .stdout(predicate::str::contains("wc").and(predicate::str::contains("sdd/sdd-0-rq")));
}

#[test]
fn list_alias_ls_works() {
    let ctx = TestContext::new();
    install_sample_catalog(&ctx);

    ctx.cli()
        .arg("ls")
        .assert()
        .success()
        .stdout(predicate::str::contains("wc").and(predicate::str::contains("sdd/sdd-0-rq")));
}

#[test]
fn list_marks_broken_snippet_and_exits_nonzero() {
    let ctx = TestContext::new();
    ctx.write_snippet("good/ok.md", "---\ntitle: Good One\n---\nbody\n");
    ctx.write_snippet("bad/broken.md", "---\ntitle: [unclosed array\n---\nbody\n");

    ctx.cli().arg("list").assert().failure().stdout(
        predicate::str::contains("good/ok")
            .and(predicate::str::contains("Good One"))
            .and(predicate::str::contains("bad/broken"))
            .and(predicate::str::contains("[invalid front matter")),
    );
}
