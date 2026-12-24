use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::{Value, json};

use crate::builder::DOCUMENT;

#[derive(Default)]
pub struct Document {
    pub segments: Vec<Segment>,
}

pub enum Segment {
    Prose(String),
    Code(CodeCell),
}

pub struct CodeCell {
    pub source: String,
    pub outputs: Vec<Output>,
}

pub enum DisplayData {
    Text(String),
    Binary(Vec<u8>),
}

pub enum Output {
    Stream {
        name: StreamName,
        text: String,
    },
    Display {
        mime: String,
        data: DisplayData,
    },
    Error {
        ename: String,
        evalue: String,
        traceback: Vec<String>,
    },
}

pub enum StreamName {
    Stdout,
    Stderr,
}

fn split_lines(text: &str) -> Vec<String> {
    if text.is_empty() {
        return Vec::new();
    }

    text.split_inclusive('\n').map(String::from).collect()
}

impl Document {
    pub fn to_ipynb(&self) -> Result<String, serde_json::Error> {
        /// Split a leading `---` ... `---` YAML block off the start of `text`.
        /// Returns (front matter including both fences, the rest).
        fn split_front_matter(text: &str) -> Option<(&str, &str)> {
            let rest = text.strip_prefix("---\n")?;
            let mut offset = 0;
            for line in rest.split_inclusive('\n') {
                offset += line.len();
                if line.trim_end() == "---" {
                    let end = "---\n".len() + offset;
                    return Some((&text[..end], &text[end..]));
                }
            }
            None
        }

        let mut cells: Vec<Value> = Vec::new();
        let mut execution_count = 0;

        for (i, segment) in self.segments.iter().enumerate() {
            match segment {
                Segment::Prose(source) => {
                    let mut body = source.as_str();

                    // Quarto reads front matter from a raw cell at the top.
                    if i == 0
                        && let Some((front, rest)) = split_front_matter(body)
                    {
                        let id = format!("cell-{}", cells.len() + 1);
                        cells.push(json!({
                            "cell_type": "raw",
                            "id": id,
                            "metadata": {},
                            "source": split_lines(front.trim_end()),
                        }));
                        body = rest;
                    }

                    // Drop the stray blank lines left by slicing around code blocks.
                    let body = body.trim_start_matches('\n').trim_end();
                    if !body.is_empty() {
                        let id = format!("cell-{}", cells.len() + 1);
                        cells.push(json!({
                            "cell_type": "markdown",
                            "id": id,
                            "metadata": {},
                            "source": split_lines(body),
                        }));
                    }
                }

                Segment::Code(code) => {
                    execution_count += 1;

                    let outputs: Vec<Value> = code
                        .outputs
                        .iter()
                        .map(|output| match output {
                            Output::Stream { name, text } => {
                                let name = match name {
                                    StreamName::Stdout => "stdout",
                                    StreamName::Stderr => "stderr",
                                };

                                json!({
                                    "output_type": "stream",
                                    "name": name,
                                    "text": split_lines(text),
                                })
                            }

                            Output::Display { mime, data } => {
                                let mut bundle = serde_json::Map::new();

                                match data {
                                    DisplayData::Text(text) => {
                                        // nbformat stores JSON MIME types as objects, not strings.
                                        let value = if mime == "application/json"
                                            || mime.ends_with("+json")
                                        {
                                            serde_json::from_str::<Value>(text)
                                                .unwrap_or_else(|_| json!(split_lines(text)))
                                        } else {
                                            json!(split_lines(text))
                                        };
                                        bundle.insert(mime.clone(), value);

                                        if mime != "text/plain" {
                                            bundle.insert(
                                                "text/plain".into(),
                                                json!(split_lines(text)),
                                            );
                                        }
                                    }
                                    DisplayData::Binary(bytes) => {
                                        bundle.insert(mime.clone(), json!(STANDARD.encode(bytes)));
                                        bundle.insert(
                                            "text/plain".into(),
                                            json!([format!("<{mime}, {} bytes>", bytes.len())]),
                                        );
                                    }
                                }

                                json!({
                                    "output_type": "display_data",
                                    "data": bundle,
                                    "metadata": {},
                                })
                            }
                            Output::Error {
                                ename,
                                evalue,
                                traceback,
                            } => json!({
                                "output_type": "error",
                                "ename": ename,
                                "evalue": evalue,
                                "traceback": traceback,
                            }),
                        })
                        .collect();

                    let id = format!("cell-{}", cells.len() + 1);
                    cells.push(json!({
                        "cell_type": "code",
                        "id": id,
                        "execution_count": execution_count,
                        "metadata": {},
                        // Jupyter convention: no trailing newline on the last line.
                        "source": split_lines(code.source.trim_end_matches('\n')),
                        "outputs": outputs,
                    }));
                }
            }
        }

        let notebook = json!({
            "cells": cells,
            "metadata": {
                "kernelspec": {
                    "display_name": "Rust",
                    "language": "rust",
                    "name": "rust",
                },
                "language_info": {
                    "name": "rust",
                    "file_extension": ".rs",
                    "mimetype": "text/rust",
                },
            },
            "nbformat": 4,
            "nbformat_minor": 5,
        });

        serde_json::to_string_pretty(&notebook)
    }
}

pub fn finish() {
    let ipynb = DOCUMENT
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .to_ipynb()
        .expect("failed to convert document to ipynb");
    println!("{ipynb}");
}
