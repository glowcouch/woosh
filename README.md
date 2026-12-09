# The goal

We want to pull code blocks from a markdown file and stich them into a rust binary file. Other tools do this, but we also want to get output back from the rust file and put it after the code blocks in the markdown file. Basically jupyter but without repl.

# How?

## Running

First we extract the code blocks, then stitch them together and wrap in a `fn main`. Pretty simple.

We'll also inject some macros to output markers

## Getting output

Output will be collected via stdout. We'll have to parse this (alongside some markers) and somehow turn this into something useful.

## Per cell output mechanism

Write some kind of marker to stdout that lets us know where cells begin and end.
This should be a "begin new cell" marker. This should also be outputted to stderr, and we will collect output from stderr and stdout seperately.

We'll use this:

```
\x1e<<<WOOSH:CELL>>>\x1e
```

We output a `WOOSH:DONE` at the end so we know that it didn't crash.

## Formatting the output

Once we've parsed the file, run the code, and collected per-cell outputs we need to put them somewhere.

`qmd` files seem to support setting code blocks as an output:

```
{.text .cell-output .cell-output-stdout}
```

So we can just make a new qmd file from the original.

## Custom cell output types

We can have a function that you can call from your code that wraps the output in some markers that say to format it differently.

Something like this marker:

```
\x1e<<<WOOSH:FORMAT:text/html>>>\x1e
<your html here />
\x1e<<<WOOSH:FORMAT:text/plain>>>\x1e
```

It would default to `text/plain` at the beginning of a cell.
