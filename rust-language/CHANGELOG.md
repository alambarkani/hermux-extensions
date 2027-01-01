# Changelog

## 0.4.1

- Describes what HermuxCode 0.11.0 adds: formatting, quick fixes and finding all references. Earlier versions of HermuxCode still work without them.

## 0.4.0

Needs HermuxCode 0.8.0 or later.

- Shows the errors and warnings of the Rust compiler whenever a file is saved, by running `cargo check`. Mistakes that rust-analyzer finds by itself appear while typing.
- Goes to the definition of a symbol, also in dependencies and the standard library.

## 0.3.0

Needs HermuxCode 0.7.0 or later.

- Suggests code while you type, and adds the imports that a suggestion needs.
- Shows the parameters of the call that you are writing.
- Explains types and functions under the pointer.
- Tells HermuxCode what each word is, so that methods, macros, parameters and more get colors of their own, and names that Rust does not know stand out.

## 0.2.0

- Includes rust-analyzer (release 2026-12-28), so it no longer has to be installed with rustup.

## 0.1.0

- Renames symbols with an installed rust-analyzer.
