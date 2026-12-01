# Contributing

Start from one observable behavior. For a parser, state, execution or installer change, include a small regression case that exercises its public entry point. Use temporary repositories for filesystem tests. Keep changes to generated integrations in the canonical skill library or adapter code.

Run the formatter, Clippy with warnings denied, the test suite and the release build before submitting. Include the command used and its actual outcome. Report security concerns privately. [Development guide](docs/DEVELOPMENT.md) · [Security](SECURITY.md)
