use std::io::{Read, Write};
use std::sync::Mutex;

struct Capture {
    out: gag::BufferRedirect,
    err: gag::BufferRedirect,
}

static ACTIVE: Mutex<Option<Capture>> = Mutex::new(None);

/// Start capturing stdout and stderr (at the fd level, so libraries,
/// other threads and `dbg!` are included). Pair with `end_capture`.
pub fn begin_capture() -> std::io::Result<()> {
    let mut active = ACTIVE.lock().unwrap_or_else(|e| e.into_inner());
    if active.is_some() {
        return Err(std::io::Error::other(
            "begin_capture called while already capturing",
        ));
    }

    // Rust's stdout is line-buffered: flush so earlier partial lines
    // reach the real stream instead of landing in this cell's capture.
    let _ = std::io::stdout().flush();
    let _ = std::io::stderr().flush();

    // If the second redirect fails, the first is dropped and restored.
    *active = Some(Capture {
        out: gag::BufferRedirect::stdout()?,
        err: gag::BufferRedirect::stderr()?,
    });
    Ok(())
}

/// Stop capturing, restore the real streams, and return (stdout, stderr).
///
/// Returns None if there is no capture to stop
pub fn end_capture() -> std::io::Result<Option<(String, String)>> {
    if let Some(cap) = ACTIVE.lock().unwrap_or_else(|e| e.into_inner()).take() {
        // Push any buffered output into the capture before reading it back.
        let _ = std::io::stdout().flush();
        let _ = std::io::stderr().flush();

        let (mut out, mut err) = (Vec::new(), Vec::new());
        cap.out.into_inner().read_to_end(&mut out)?;
        cap.err.into_inner().read_to_end(&mut err)?;

        Ok(Some((
            String::from_utf8_lossy(&out).into_owned(),
            String::from_utf8_lossy(&err).into_owned(),
        )))
    } else {
        Ok(None)
    }
}
