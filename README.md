# The goal

We want to pull code blocks from a markdown file and stich them into a rust binary file. Other tools do this, but we also want to get output back from the rust file and put it after the code blocks in the markdown file. Basically jupyter but without repl.

# How?

We're doing it a bit weirdly - the outputted rust file will generate the jupyter file itself.

## Running

First we extract the code blocks, then stitch them together and wrap in a `fn main`. Pretty simple.

We'll also inject:

- any async stuff that the user wants (e.g. tokio)
- a panic hook
- stuff to capture stdout of a cell
- stuff to embed markdown/prose
- stuff to write the document

## Getting output

We'll use the `gag` crate to capture stdout and stderr.

## Writing prose

We'll encode prose to base64 to avoid annoying escaping issues.

## Per cell output mechanism

We'll have begin and end macros to start capturing and stop capturing.

Once we have the output we'll add a code block to the document.

## Formatting the output

We'll just store a document structure as we go.

We'll use jupyter as the output type.

## Custom cell output types

We can have a function that you can call from your code that wraps the output in some markers that say to format it differently.

Something like this marker:

```
\x1e<<<WOOSH:FORMAT:text/html>>>\x1e
<your html here />
\x1e<<<WOOSH:FORMAT:text/plain>>>\x1e
```

It would default to `text/plain` at the beginning of a cell.
