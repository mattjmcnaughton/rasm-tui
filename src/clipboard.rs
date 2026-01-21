use std::io::Write;
use std::process::{Command, Stdio};

/// Copy text to the system clipboard using pbcopy (macOS).
pub fn copy_to_clipboard(text: &str) -> std::io::Result<()> {
    let mut child = Command::new("pbcopy")
        .stdin(Stdio::piped())
        .spawn()?;

    if let Some(stdin) = child.stdin.as_mut() {
        stdin.write_all(text.as_bytes())?;
    }

    child.wait()?;
    Ok(())
}
