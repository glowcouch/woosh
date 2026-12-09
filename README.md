# Woosh

I made this because I really wanted to use rust in a jupyter notebook, but evcxr didn't quite work for me.

This tool parses markdown files, extracts code blocks, and stiches them together into a rust binary. This generated binary can then be run to produce a jupyter notebook file. This has the benefit of not trying to handle rust's crate structure for you - you decide where the generated file goes and what deps it has.

## How?

### Building the rust file

First we extract the code blocks, then stitch them together and wrap in a `fn main`. Pretty simple.

We also inject:

- any async stuff that the user wants (e.g. tokio)
- a panic hook
- stuff to capture stdout of a cell
- stuff to embed markdown/prose
- stuff to write the document

We encode markdown and code to base64 before passing into injected code to avoid annoying escaping issues.

### Running the rust file

We store a running document in a global static and have various functions that append to it (most of which are called by the injected code).

We use the `gag` crate to capture stdout and stderr; there are `start_cell` and `end_cell` functions that wrap the code in a cell and capture the output.

We have a set of functions that "display" by appending to the current document. Unfortunately, this means that anything you manually display is out of order from stdout.

At the end of the program we write the document to stdout.
