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

fn error_type(cfg: Option<&WooshConfig>) -> &str {
    cfg.and_then(|c| c.error_type.as_deref())
        .unwrap_or(DEFAULT_ERROR_TYPE)
}

pub fn generate_main<'a>(
    segs: impl IntoIterator<Item = &'a Segment>,
    cfg: Option<&WooshConfig>,
) -> String {
    let is_async = matches!(cfg.and_then(|c| c.runtime.as_ref()), Some(Runtime::Tokio));
    let err = error_type(cfg);

    // Everything in `open` stays on line 1, with the header.
    let (open, close) = if is_async {
        (
            "let result = woosh::__internal::futures_util::FutureExt::catch_unwind(\
             std::panic::AssertUnwindSafe(async { ",
            format!("Ok::<(), {err}>(())\n}})).await;\n"),
        )
    } else {
        (
            "let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| { ",
            format!("Ok::<(), {err}>(())\n}}));\n"),
        )
    };

    let mut out = Out::new();
    out.push(&main_header(cfg));
    out.push(" { ");
    out.push(open);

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
    out.push(&close);
    out.push(
        "woosh::__internal::end_cell();\n\
         woosh::__internal::finish();\n\
         result.unwrap_or_else(|_| std::process::exit(101))\n\
         }\n",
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
