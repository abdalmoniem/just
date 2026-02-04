use super::*;

#[test]
fn bare_bash_in_shebang() {
  if cfg!(windows) {
    return;
  }

  Test::new()
    .justfile(
      "
        default:
            #!bash
            echo FOO
      ",
    )
    .stdout("FOO\n")
    .success();
}
