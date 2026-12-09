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
        Some(Runtime::Tokio) => ("#[tokio::main]\n", "async "),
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

pub fn generate_main<'a>(
    cells: impl Iterator<Item = &'a Segment>,
    cfg: Option<&WooshConfig>,
) -> String {
    let inner = cells
        .map(|seg| match seg {
            Segment::Markdown(md) => generate_prose(md),
            Segment::Rust(code) => generate_cell(code),
        })
        .collect::<Vec<_>>()
        .join("\n");
    let main_header = main_header(cfg);

    format!(
        r#"
{main_header} {{
{inner}

woosh::__internal::finish();

Ok(())
}}
"#
    )
}

pub fn generate_rust_code(md: &str) -> Result<String, yaml_serde::Error> {
    let cfg = meta(md)?.woosh;
    let segs = segments(md);
    Ok(generate_main(segs.iter(), cfg.as_ref()))
}
