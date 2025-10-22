# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

`catr` is a Rust implementation of the Unix `cat` command with line numbering support. This is a learning project from "Command-Line Rust" that demonstrates building CLI tools with proper argument parsing, file I/O, stdin handling, and comprehensive integration testing.

## Build and Test Commands

```bash
# Build the project
cargo build

# Run the program
cargo run -- [FILES...]
cargo run -- -n [FILES...]  # Number all lines
cargo run -- -b [FILES...]  # Number non-blank lines

# Run all tests
cargo test

# Run a specific test
cargo test <test_name>
# Examples:
cargo test usage
cargo test fox_n
cargo test all_b

# Run tests with output
cargo test -- --nocapture
```

## Architecture

### Main Components

- **src/main.rs**: Currently a placeholder. The main implementation should:
  - Parse CLI arguments using `clap` (already in dependencies)
  - Handle file arguments and stdin (when `-` is provided or no files given)
  - Implement `-n` flag (number all lines) and `-b` flag (number non-blank lines only)
  - Print file contents to stdout with appropriate line numbering
  - Handle file errors gracefully (print to stderr but continue processing other files)

- **tests/cli.rs**: Integration tests using `assert_cmd` framework
  - Tests help message display
  - Tests file error handling (non-existent files)
  - Tests stdin input with `-`
  - Tests single and multiple file processing
  - Tests line numbering flags (`-n`, `-b`)

### Test Strategy

The test suite follows a pattern-based approach:

1. **Helper Functions**:
   - `gen_bad_file()`: Generates random non-existent filename for error testing
   - `run(args, expected_file)`: Runs program with file arguments, compares output against expected file
   - `run_stdin(input_file, args, expected_file)`: Runs program with stdin input

2. **Test Data Organization**:
   - `tests/inputs/`: Source files for testing (empty.txt, fox.txt, spiders.txt, the-bustle.txt)
   - `tests/expected/`: Expected output files with naming pattern: `<input>.txt[.n|.b][.stdin].out`
     - `.out`: Plain output
     - `.n.out`: Output with `-n` flag (all lines numbered)
     - `.b.out`: Output with `-b` flag (non-blank lines numbered)
     - `.stdin.out`: Output when reading from stdin

3. **Expected Behavior**:
   - Missing files should print error to stderr with pattern: `<filename>: .* (os error 2)` but exit successfully
   - Line numbering format should match expected output files exactly
   - When reading from stdin, use `-` as the file argument
   - Multiple files are concatenated in order

## Dependencies

- `clap`: CLI argument parsing
- `anyhow`: Error handling with `Result` type
- `assert_cmd`: Integration testing framework for CLI programs
- `predicates`: Assertions for command output
- `pretty_assertions`: Enhanced assertion output for failed tests
- `rand`: Random filename generation for error testing
