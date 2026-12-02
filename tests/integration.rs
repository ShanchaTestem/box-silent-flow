use assert_cmd::Command;

#[test]
fn test_no_args() {
    Command::cargo_bin("box_silent_flow")
        .unwrap()
        .assert()
        .success();
}