# Contributing to csv

Thanks for helping! csv is BinX's package for files of rows, like the ones spreadsheets, banks and databases give.

## Reporting a problem or an idea

Questions and open-ended ideas go to the [discussions board](https://github.com/orgs/binx-lang/discussions), shared by every BinX repository. For a bug or a concrete change, use the issue forms: they ask for what's needed to act on it (a few rows of the file, with names and numbers you made up, the `csv.Format`, what you expected, `binx --version`). Search the issues first; it may already be there. A security problem (a crash or a hang on a hostile file, or a formula that `"marked"` lets through) goes to GitHub's private [Report a vulnerability](https://github.com/binx-packages/csv/security/advisories/new) form, never a public issue.

## Pull requests

Every change comes with a test, and `./test.sh` passes: it runs the tests and requires every line of the package to run. Format with `binx fmt`, and say what changed in the README.

Two rules come before all others. **No file may be slow or stop the program**, whoever wrote it: twice as long takes twice the time (`tests/hostile_test.bx`). And **the package needs no permission**: `binx check --permissions csv.bx` says that nothing reaches files or the network. The program opens the file and gives the bytes.

- A change to reading or writing also runs with other random texts: `binx test tests/hostile_test.bx --seed 1`, and 2, 3...
- The files of `tests/data/` are what Go and Rust answer. `tools/make.sh` makes them again. Don't edit them by hand.
- `reading/scan.bx`, `reading/cells.bx` and `writing/signs.bx` only calculate, on numbers and bytes, so that LLVM compiles them. A text or a type in them would make them many times slower.
- A change that touches speed comes with the numbers of `bench/run.sh` before and after.

For anything bigger than a fix, open an issue first. One pull request per change.

Everything else (how to behave, what makes a good change) is in the [BinX contributing guide](https://github.com/binx-lang/compiler/blob/main/CONTRIBUTING.md).

## License of contributions

This repository is licensed under the [Apache License, Version 2.0](LICENSE). By sending a pull request, you agree that your contribution is licensed the same way (section 5 of the license), including its patent grant. Only send code you wrote yourself, or code whose license allows it.
