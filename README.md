# rust-file-search

A simple Rust CLI tool to search for files by name in a directory.

## Usage

Build and run the program:

```sh
cargo run -- <directory> <query>
```

- `<directory>`: The folder to search in
- `<query>`: The text to look for in filenames

Example:

```sh
cargo run -- ./some_folder report
```

This will print all files in `./some_folder` whose names contain "report".

## Running Tests

To run the tests:

```sh
cargo test
```
