use crate::parsing::{Runtime, WooshConfig, meta, rust_code, segments};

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

pub fn generate_cell(code: &str) -> String {
    format!(
        r#"
woosh::woosh_cell!();
{code}
"#
    )
}

pub fn generate_main<'a>(
    cells: impl Iterator<Item = &'a str>,
    cfg: Option<&WooshConfig>,
) -> String {
    let inner = cells.map(generate_cell).collect::<Vec<_>>().join("\n");
    let main_header = main_header(cfg);

    format!(
        r#"
{main_header} {{
{inner}
woosh::woosh_done!();

Ok(())
}}
"#
    )
}

pub fn generate_rust_code(md: &str) -> Result<String, yaml_serde::Error> {
    let cfg = meta(md)?.woosh;
    let segs = segments(md);
    Ok(generate_main(rust_code(&segs), cfg.as_ref()))
}
