use std::fs::{read_to_string, write};
use woosh::stitching::generate_rust_code;

fn main() {
    let input = read_to_string("src/main.qmd").unwrap();

    let rust = generate_rust_code(&input).unwrap();

    write("src/_main.rs", rust).unwrap();
}
