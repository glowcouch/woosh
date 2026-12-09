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
    Stream { name: StreamName, text: String },
    Display { mime: String, data: DisplayData },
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
        let mut cells = Vec::new();

        for segment in &self.segments {
            let cell = match segment {
                Segment::Prose(source) => {
                    json!({
                        "cell_type": "markdown",
                        "metadata": {},
                        "source": split_lines(source),
                    })
                }

                Segment::Code(code) => {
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
                                let data = match data {
                                    DisplayData::Text(text) => {
                                        json!(split_lines(text))
                                    }
                                    DisplayData::Binary(bytes) => {
                                        json!(STANDARD.encode(bytes))
                                    }
                                };

                                json!({
                                    "output_type": "display_data",
                                    "data": {
                                        mime: data
                                    },
                                    "metadata": {},
                                })
                            }
                        })
                        .collect();

                    json!({
                        "cell_type": "code",
                        "execution_count": 1,
                        "metadata": {},
                        "source": split_lines(&code.source),
                        "outputs": outputs,
                    })
                }
            };

            cells.push(cell);
        }

        let notebook = json!({
            "cells": cells,
            "metadata": {},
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
