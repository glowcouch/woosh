use clap::Parser;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "woosh", version, about = "a rust qmd executor")]
struct Args {
    /// Input Quarto Markdown file
    input: PathBuf,

    /// Override the generated Rust output path
    #[arg(short, long)]
    output: Option<PathBuf>,
}

fn main() {
    if let Err(err) = run() {
        eprintln!("error: {err}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    if args.input.extension().is_none_or(|ext| ext != "qmd") {
        return Err("input file must have a .qmd extension".into());
    }

    let source = std::fs::read_to_string(&args.input)?;

    let generated = woosh::generate_rust_code(&source)?;

    let output = args.output.unwrap_or_else(|| {
        let filename = args
            .input
            .file_name()
            .expect("invalid input filename")
            .to_string_lossy();

        args.input
            .with_file_name(format!("_{}", filename))
            .with_extension("rs")
    });

    std::fs::write(&output, generated)?;

    println!("Generated {}", output.display());

    Ok(())
}
