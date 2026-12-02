# box-silent-flow

![CI](https://img.shields.io/github/actions/workflow/status/ShanchaTestem/box-silent-flow/ci.yml?branch=main&label=CI) ![Rust](https://img.shields.io/badge/rust-1.70+-DEA584) ![License](https://img.shields.io/github/license/ShanchaTestem/box-silent-flow?color=blue) ![Version](https://img.shields.io/badge/version-1.9.8-green)

A memory-safe Rust CLI for batch text processing. box-silent-flow reads input files, applies line-by-line transformations (trim, enumerate, format), and outputs results. Built with Clap derive macros for ergonomic CLI arguments, Rayon for parallel line processing, and Serde for TOML/JSON config. Compiles to a single static binary with no runtime dependencies.

## Features

- Verbose mode with timing (Instant::now/elapsed) and line count
- Stdin support: `cat file.txt | box-silent-flow --output -`
- Clap derive macros for ergonomic CLI arguments (--input, --output, --verbose)
- Rayon-powered parallel line processing for large files
- 100% safe Rust -- no unsafe blocks
- Integration tests with assert_cmd and predicates

## Prerequisites

- Rust 1.70 or higher (stable toolchain)
- Cargo (included with Rust)

## Installation

```bash
cargo install box_silent_flow
# or from source
git clone https://github.com/ShanchaTestem/box-silent-flow.git
cd box-silent-flow && cargo build --release
```

## Usage

```bash
# Process a file with default settings
box_silent_flow --input file.txt --output result.txt

# With verbose output and line numbering
box_silent_flow -v --input file.txt
# => Processed 42 lines
# => Done in 1.23ms

# Process from stdin
cat file.txt | box_silent_flow --output -
```

## Project Structure

```
box-silent-flow/
├── src/main.rs
├── tests/integration_test.rs
├── Cargo.toml
├── README.md  LICENSE  CHANGELOG.md  CONTRIBUTING.md  CODE_OF_CONDUCT.md
├── .github/
│   ├── workflows/ci.yml
│   ├── ISSUE_TEMPLATE/
│   │   ├── bug_report.md
│   │   └── feature_request.md
│   └── PULL_REQUEST_TEMPLATE.md
└── .gitignore
```

## Running Tests

```bash
cargo test
# with output
cargo test -- --nocapture
```

## FAQ

**Is this production-ready?**
Yes, box-silent-flow includes tests, CI/CD, and documentation. However, you should review the code and adapt it to your specific needs before deploying.

**Can I use this in my project?**
Yes, box-silent-flow is licensed under the MIT. See the [LICENSE](LICENSE) file for details.

**How do I report a bug?**
Please [open an issue](https://github.com/ShanchaTestem/box-silent-flow/issues/new?template=bug_report.md) using the bug report template.

**How do I request a feature?**
Please [open an issue](https://github.com/ShanchaTestem/box-silent-flow/issues/new?template=feature_request.md) using the feature request template.

**How can I contribute?**
See [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

## Contributing

Contributions are welcome! Please read [CONTRIBUTING.md](CONTRIBUTING.md) for detailed guidelines.

Quick start:

1. Fork the repository
2. Create a feature branch: `git checkout -b feature/my-feature`
3. Make your changes and run tests (see [Running Tests](#running-tests) above)
4. Commit with a clear message: `git commit -am 'Add: my feature'`
5. Push to your fork: `git push origin feature/my-feature`
6. Open a Pull Request

Please ensure all tests pass before submitting a pull request.

## Changelog

See [CHANGELOG.md](CHANGELOG.md) for a list of changes and version history.

## License

This project is licensed under the MIT -- see the [LICENSE](LICENSE) file for details.

Copyright (c) 2026 maya dubois.
