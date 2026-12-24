#[cfg(feature = "core-image")]
use std::io::Cursor;

#[cfg(feature = "core-image")]
use image::{DynamicImage, ImageFormat::Png};

use crate::{
    builder::{DOCUMENT, interrupt_cell},
    doc::{DisplayData, Output, Segment},
};

fn push_output(output: Output) {
    interrupt_cell();

    let mut document = DOCUMENT.lock().unwrap_or_else(|e| e.into_inner());

    let Some(Segment::Code(cell)) = document.segments.last_mut() else {
        panic!("output pushed without an active code cell");
    };

    cell.outputs.push(output);
}

pub fn woosh_error(ename: impl Into<String>, evalue: impl Into<String>) {
    let (ename, evalue) = (ename.into(), evalue.into());
    push_output(Output::Error {
        traceback: vec![],
        ename,
        evalue,
    });
}

fn display(data: DisplayData, mime: &str) {
    push_output(Output::Display {
        mime: mime.to_string(),
        data,
    });
}

pub fn woosh_text(text: impl Into<String>) {
    display(DisplayData::Text(text.into()), "text/plain");
}

pub fn woosh_markdown(markdown: impl Into<String>) {
    display(DisplayData::Text(markdown.into()), "text/markdown");
}

pub fn woosh_html(html: impl Into<String>) {
    display(DisplayData::Text(html.into()), "text/html");
}

pub fn woosh_svg(svg: impl Into<String>) {
    display(DisplayData::Text(svg.into()), "image/svg+xml");
}

pub fn woosh_json(json: impl Into<String>) {
    display(DisplayData::Text(json.into()), "application/json");
}

pub fn woosh_png(bytes: Vec<u8>) {
    display(DisplayData::Binary(bytes), "image/png");
}

pub fn woosh_jpeg(bytes: Vec<u8>) {
    display(DisplayData::Binary(bytes), "image/jpeg");
}

pub fn woosh_gif(bytes: Vec<u8>) {
    display(DisplayData::Binary(bytes), "image/gif");
}

pub fn woosh_pdf(bytes: Vec<u8>) {
    display(DisplayData::Binary(bytes), "application/pdf");
}

#[cfg(feature = "core-image")]
pub fn woosh_image(image: DynamicImage) {
    let mut bytes = Vec::new();
    image.write_to(Cursor::new(&mut bytes), Png).unwrap();
    woosh_png(bytes);
}
