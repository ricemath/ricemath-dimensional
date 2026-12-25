//! Skip rule for the tests of the repository tools. Library tests never use it.

/// Returns true, and prints the reason, when `python3` cannot run here.
pub(crate) fn skip_without_python() -> bool {
    !crate::tool_present::tool_present("python3", "--version")
}
