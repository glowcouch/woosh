use pulldown_cmark::{CodeBlockKind, Event, MetadataBlockKind, Options, Parser, Tag, TagEnd};

const OPTIONS: Options = Options::ENABLE_YAML_STYLE_METADATA_BLOCKS;

#[derive(serde::Deserialize, Default)]
pub struct Meta {
    pub woosh: Option<WooshConfig>,
}

#[derive(serde::Deserialize)]
pub enum Runtime {
    Tokio,
}

#[derive(serde::Deserialize, Default)]
pub struct WooshConfig {
    pub runtime: Option<Runtime>,
    pub error_type: Option<String>,
}

/// Parse the document's front matter into `Meta`.
/// A document with no front matter, or an empty one, gives `Meta::default()`.
/// Unknown keys (jupytext, kernelspec, ...) are ignored.
pub fn meta(md: &str) -> Result<Meta, yaml_serde::Error> {
    match front_matter(md) {
        Some(yaml) if !yaml.trim().is_empty() => yaml_serde::from_str(&yaml),
        _ => Ok(Meta::default()),
    }
}

/// Raw YAML between the leading `---` fences, if the document has any.
pub fn front_matter(md: &str) -> Option<String> {
    let mut buf = String::new();
    let mut in_block = false;

    for event in Parser::new_ext(md, OPTIONS) {
        match event {
            Event::Start(Tag::MetadataBlock(MetadataBlockKind::YamlStyle)) => in_block = true,
            Event::Text(t) if in_block => buf.push_str(&t),
            Event::End(TagEnd::MetadataBlock(_)) => return Some(buf),
            // Metadata is only recognised at the very start of the document,
            // so any other first event means there isn't any.
            _ if !in_block => return None,
            _ => {}
        }
    }
    None
}

#[derive(Debug, Clone, PartialEq)]
pub enum Segment {
    /// Everything between rust blocks, verbatim from the source.
    Markdown(String),
    /// The contents of a ```rust block.
    Rust(String),
}

pub fn segments(md: &str) -> Vec<Segment> {
    let mut out = Vec::new();
    let mut last_end = 0; // end of the previous rust block (or start of file)
    let mut current: Option<(String, usize)> = None; // (code so far, block start)

    for (event, range) in Parser::new_ext(md, OPTIONS).into_offset_iter() {
        match event {
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(info)))
                if info.split_whitespace().next() == Some("rust") =>
            {
                current = Some((String::new(), range.start));
            }
            Event::Text(t) => {
                if let Some((buf, _)) = current.as_mut() {
                    buf.push_str(&t);
                }
            }
            Event::End(TagEnd::CodeBlock) => {
                if let Some((code, start)) = current.take() {
                    let prose = &md[last_end..start];
                    if !prose.trim().is_empty() {
                        out.push(Segment::Markdown(prose.to_string()));
                    }
                    out.push(Segment::Rust(code));
                    last_end = range.end;
                }
            }
            _ => {}
        }
    }

    let tail = &md[last_end..];
    if !tail.trim().is_empty() {
        out.push(Segment::Markdown(tail.to_string()));
    }
    out
}

/// Just the code of each rust segment, in order.
pub fn rust_code(segments: &[Segment]) -> impl Iterator<Item = &str> {
    segments.iter().filter_map(|s| match s {
        Segment::Rust(code) => Some(code.as_str()),
        Segment::Markdown(_) => None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Normalise segments so tests don't depend on exact blank-line handling
    /// at the block boundaries.
    fn simplify(md: &str) -> Vec<(&'static str, String)> {
        segments(md)
            .into_iter()
            .map(|s| match s {
                Segment::Markdown(m) => ("md", m.trim().to_string()),
                Segment::Rust(c) => ("rust", c),
            })
            .collect()
    }

    #[test]
    fn prose_and_code_interleave_in_order() {
        let md = "# Title\n\nIntro.\n\n```rust\nlet x = 1;\n```\n\nMiddle.\n\n```rust\nprintln!(\"{x}\");\n```\n\nOutro.\n";
        assert_eq!(
            simplify(md),
            vec![
                ("md", "# Title\n\nIntro.".into()),
                ("rust", "let x = 1;\n".into()),
                ("md", "Middle.".into()),
                ("rust", "println!(\"{x}\");\n".into()),
                ("md", "Outro.".into()),
            ]
        );
    }

    #[test]
    fn non_rust_blocks_stay_in_markdown() {
        let md = "Before.\n\n```python\nprint(1)\n```\n\n```rust\nlet y = 2;\n```\n";
        let segs = simplify(md);
        assert_eq!(segs.len(), 2);
        assert_eq!(segs[0].0, "md");
        assert!(segs[0].1.contains("print(1)"));
        assert_eq!(segs[1], ("rust", "let y = 2;\n".into()));
    }

    #[test]
    fn longer_fence_can_contain_shorter_fence() {
        let md = "````rust\n```\nnested\n```\n````\n";
        assert_eq!(simplify(md), vec![("rust", "```\nnested\n```\n".into())]);
    }

    #[test]
    fn adjacent_blocks_produce_no_empty_markdown() {
        let md = "```rust\na();\n```\n```rust\nb();\n```\n";
        assert_eq!(
            simplify(md),
            vec![("rust", "a();\n".into()), ("rust", "b();\n".into())]
        );
    }

    #[test]
    fn no_rust_blocks_gives_single_markdown_segment() {
        let md = "Just prose.\n\n- a list\n";
        assert_eq!(simplify(md), vec![("md", "Just prose.\n\n- a list".into())]);
    }

    #[test]
    fn empty_input_gives_no_segments() {
        assert!(segments("").is_empty());
    }
}
