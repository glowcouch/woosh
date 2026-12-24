use base64::{Engine, engine::general_purpose::STANDARD};

use crate::{
    capture::{begin_capture, end_capture},
    doc::{CodeCell, Document, Output, Segment, StreamName},
};

pub static DOCUMENT: once_cell::sync::Lazy<std::sync::Mutex<Document>> =
    once_cell::sync::Lazy::new(|| std::sync::Mutex::new(Document::default()));

pub fn prose(base64_source: &str) {
    let source = String::from_utf8(
        STANDARD
            .decode(base64_source)
            .expect("invalid base64 source"),
    )
    .expect("invalid utf-8 source");

    DOCUMENT
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .segments
        .push(Segment::Prose(source));
}

pub fn start_cell(base64_source: &str) {
    DOCUMENT
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .segments
        .push(Segment::Code(CodeCell {
            source: String::from_utf8(
                STANDARD
                    .decode(base64_source)
                    .expect("invalid base64 source"),
            )
            .expect("invalid utf-8 source"),
            outputs: Vec::new(),
        }));

    begin_capture().expect("failed to start capturing stdout/stderr");
}

/// Transfers captured output into the current cell.
///
/// Does nothing if there isn't any output being captured.
pub fn end_cell() {
    if let Some((stdout, stderr)) = end_capture().expect("failed to stop capturing stdout/stderr") {
        let mut document = DOCUMENT.lock().unwrap_or_else(|e| e.into_inner());

        let Some(Segment::Code(cell)) = document.segments.last_mut() else {
            panic!("end_cell called without a matching start_cell");
        };

        if !stdout.is_empty() {
            cell.outputs.push(Output::Stream {
                name: StreamName::Stdout,
                text: stdout,
            });
        }

        if !stderr.is_empty() {
            cell.outputs.push(Output::Stream {
                name: StreamName::Stderr,
                text: stderr,
            });
        }
    }
}

/// Interrupts stdin/stderr catpture (e.g. for a different type of display)
pub fn interrupt_cell() {
    end_cell();

    begin_capture().expect("failed to start capturing stdout/stderr");
}
