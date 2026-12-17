//! Skip rule for the tests of the repository tools. Library tests never use it.

use std::process::Command;

/// Returns true, and prints the reason, when `python3` cannot run here.
pub(crate) fn skip_without_python() -> bool {
    let found = Command::new("python3")
        .args(["-I", "-c", ""])
        .output()
        .is_ok_and(|output| output.status.success());
    if !found {
        println!(
            "SKIPPED: this test of the repository tools needs python3, and it cannot run here"
        );
    }
    !found
}
