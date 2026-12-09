use base64::{Engine, engine::general_purpose::STANDARD};

use crate::parsing::{Runtime, Segment, WooshConfig, meta, segments};

const DEFAULT_ERROR_TYPE: &str = "Box<dyn std::error::Error>";

pub fn main_header(cfg: Option<&WooshConfig>) -> String {
    let runtime = cfg.as_ref().and_then(|c| c.runtime.as_ref());
    let error_type = cfg
        .as_ref()
        .and_then(|c| c.error_type.as_deref())
        .unwrap_or(DEFAULT_ERROR_TYPE);

    let (attr, asyncness) = match runtime {
        None => ("", ""),
        Some(Runtime::Tokio) => ("#[tokio::main] ", "async "),
    };

    format!("{attr}pub {asyncness}fn main() -> Result<(), {error_type}>")
}

pub fn generate_prose(md: &str) -> String {
    let source = STANDARD.encode(md);
    format!(
        r#"
woosh::__internal::prose("{source}");
"#
    )
}

pub fn generate_cell(code: &str) -> String {
    let source = STANDARD.encode(code);
    format!(
        r#"
woosh::__internal::start_cell("{source}");
{code}
woosh::__internal::end_cell();
"#
    )
}

/// Tracks which source line the next byte of output lands on.
struct Out {
    text: String,
    line: usize, // 1-based
}

impl Out {
    fn new() -> Self {
        Self {
            text: String::new(),
            line: 1,
        }
    }

    fn push(&mut self, s: &str) {
        self.line += s.bytes().filter(|&b| b == b'\n').count();
        self.text.push_str(s);
    }

    /// Emit blank lines until the next byte lands on `target`.
    fn advance_to(&mut self, target: usize) {
        debug_assert!(
            self.line <= target,
            "drifted: at line {}, wanted {target}",
            self.line
        );
        while self.line < target {
            self.push("\n");
        }
    }
}

pub fn generate_main<'a>(
    segs: impl IntoIterator<Item = &'a Segment>,
    cfg: Option<&WooshConfig>,
) -> String {
    let mut out = Out::new();

    // The header shares line 1 with the first segment, so it can't contain a newline.
    out.push(&main_header(cfg));
    out.push(" { let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| { ");

    for seg in segs {
        match seg {
            Segment::Markdown { text, line } => {
                out.advance_to(*line);
                // One statement; the source lines it covers become blank
                // lines when the next segment calls advance_to.
                out.push(&format!(
                    r#"woosh::__internal::prose("{}");"#,
                    STANDARD.encode(text)
                ));
            }
            Segment::Rust { code, line } => {
                out.advance_to(*line);
                // Replaces the opening fence line.
                out.push(&format!(
                    r#"woosh::__internal::start_cell("{}");"#,
                    STANDARD.encode(code)
                ));
                out.push("\n");
                // The cell, untouched: line k of the cell is line k of the source.
                out.push(code);
                // Replaces the closing fence line. No newline: advance_to adds it.
                out.push("woosh::__internal::end_cell();");
            }
        }
    }

    // Past the end of the source, so nothing here can shift a line.
    // terminate the last cell if there was an error
    out.push(
        "Ok(())
}));
if result.is_err() {
    woosh::__internal::end_cell();
}
woosh::__internal::finish();
result.unwrap()
}
",
    );
    out.text
}

pub fn generate_rust_code(md: &str) -> Result<String, yaml_serde::Error> {
    let cfg = meta(md)?.woosh;
    let segs = segments(md);
    Ok(generate_main(segs.iter(), cfg.as_ref()))
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn generated_lines_match_source_lines() {
        let md = include_str!("../example/src/_main.qmd");
        let generated = generate_rust_code(md).unwrap();
        let src: Vec<&str> = md.lines().collect();
        let out: Vec<&str> = generated.lines().collect();

        let mut in_rust = false;
        for (i, line) in src.iter().enumerate() {
            if line.starts_with("```rust") {
                in_rust = true;
                continue;
            }
            if in_rust && line.starts_with("```") {
                in_rust = false;
                continue;
            }
            if in_rust {
                assert_eq!(out.get(i), Some(line), "line {} drifted", i + 1);
            }
        }
    }
}
