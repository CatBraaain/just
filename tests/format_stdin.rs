use super::*;

#[test]
fn stdin_fmt_ok() {
  Test::new()
    .arg("--fmt-stdin")
    .no_justfile()
    .test_round_trip(false)
    .stdin("x:=``\n")
    .stdout("x := ``\n")
    .success();
}

#[test]
fn stdin_already_formatted() {
  Test::new()
    .arg("--fmt-stdin")
    .no_justfile()
    .test_round_trip(false)
    .stdin("x := ``\n")
    .stdout("x := ``\n")
    .success();
}

#[test]
fn stdin_parse_error() {
  Test::new()
    .arg("--fmt-stdin")
    .no_justfile()
    .test_round_trip(false)
    .stdin("!!!\n")
    .stderr_regex(
      "error: expected character `=` or `~`\n ——▶ <stdin>:1:2\n  │\n1 │ !!!\n  │  \\^\n",
    )
    .failure();
}

#[test]
fn stdin_check_ok() {
  Test::new()
    .arg("--fmt-stdin")
    .arg("--check")
    .no_justfile()
    .test_round_trip(false)
    .stdin("x := ``\n")
    .success();
}

#[test]
fn stdin_check_found_diff() {
  Test::new()
    .arg("--fmt-stdin")
    .arg("--check")
    .no_justfile()
    .test_round_trip(false)
    .stdin("x:=``\n")
    .stdout(
      "
        -x:=``
        +x := ``
      ",
    )
    .stderr(
      "
        error: formatted justfile differs from original
      ",
    )
    .failure();
}

#[test]
fn stdin_check_found_diff_quiet() {
  Test::new()
    .arg("--fmt")
    .arg("--check")
    .arg("--quiet")
    .justfile("x:=``\n")
    .failure();
}
