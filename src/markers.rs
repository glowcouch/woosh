use std::io::Write;

#[macro_export]
macro_rules! woosh_cell {
    () => {
        print!("\x1e<<<WOOSH:CELL>>>\x1e");
    };
}

#[macro_export]
macro_rules! woosh_done {
    () => {
        print!("\x1e<<<WOOSH:DONE>>>\x1e");
    };
}

/// Emit `payload` tagged with `mime`, then switch back to plain text.
/// Holds the stdout lock so the markers and payload can't be interleaved
/// with output from other threads.
pub fn woosh_display(mime: &str, payload: &str) {
    let mut out = std::io::stdout().lock();
    let _ = write!(
        out,
        "\x1e<<<WOOSH:FORMAT:{mime}>>>\x1e{payload}\x1e<<<WOOSH:FORMAT:text/plain>>>\x1e"
    );
    let _ = out.flush();
}

pub fn woosh_markdown(s: &str) {
    woosh_display("text/markdown", s);
}

pub fn woosh_html(s: &str) {
    woosh_display("text/html", s);
}

pub fn woosh_svg(s: &str) {
    woosh_display("image/svg+xml", s);
}

pub fn woosh_latex(s: &str) {
    woosh_display("text/latex", s);
}

pub fn woosh_json(s: &str) {
    woosh_display("application/json", s);
}

/// Binary images are sent base64-encoded (needs the `base64` crate).
pub fn woosh_png(bytes: &[u8]) {
    woosh_display("image/png", &base64_encode(bytes));
}

pub fn woosh_jpeg(bytes: &[u8]) {
    woosh_display("image/jpeg", &base64_encode(bytes));
}

fn base64_encode(bytes: &[u8]) -> String {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.encode(bytes)
}
