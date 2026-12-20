use std::io::Write;
use std::process::{Command, Stdio};

fn cli() -> Command {
    Command::new(env!("CARGO_BIN_EXE_edgedb"))
}

#[test]
fn runs_query_from_args() {
    let out = cli().arg("select 1 + 2;").output().unwrap();
    assert!(out.status.success());
    assert_eq!(String::from_utf8_lossy(&out.stdout), "{3}\n");
}

#[test]
fn runs_query_from_stdin() {
    let mut child = cli()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"select 'a' ++ 'b';\nselect 7 // 2;")
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    assert_eq!(String::from_utf8_lossy(&out.stdout), "{'ab'}\n{3}\n");
}

#[test]
fn reports_errors_with_location_and_nonzero_exit() {
    let out = cli().arg("select 1 + 'a';").output().unwrap();
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.starts_with("InvalidTypeError:"), "{err}");
    assert!(err.contains("--> 1:8"), "{err}");
}
