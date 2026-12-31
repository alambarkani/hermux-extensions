# Rust for HermuxCode

Colors code by its meaning and renames symbols (`F2`) across a project with [rust-analyzer](https://rust-analyzer.github.io/), which is included.

## Requirements

- Windows with a 64-bit Intel or AMD processor
- [Rust](https://rustup.rs/) with `cargo`, which rust-analyzer needs to load projects
- Recommended: the sources of the standard library, to understand types such as `Vec`. Without them, their names look like mistakes and some symbols may not be found:

  ```powershell
  rustup component add rust-src
  ```

The rustup component `rust-analyzer` is not needed.

## Use

Open the folder with the `Cargo.toml`, not only a single file. rust-analyzer starts with the first Rust file and needs a moment to load the project, longer for large ones. Until then, renaming answers "No references found at position", "content modified" or "The language server found nothing to change." and changes nothing. Try again shortly after.

## Colors

rust-analyzer tells which words are methods, macros, parameters and so on, and the theme of HermuxCode colors them. Names that it cannot find have the plain text color. This can include code that is left out for your system, such as after `#[cfg(target_os = "linux")]`. While a project loads, the colors only go by the look of the code.

## Settings

`initialization_options` in `extension.ron` takes the [settings of rust-analyzer](https://rust-analyzer.github.io/book/configuration.html) without the `rust-analyzer.` prefix, nested by their dots. An update replaces the file, so note your changes. For example, `rust-analyzer.cargo.features` becomes:

```ron
initialization_options: {
    "checkOnSave": false,
    "cargo": { "features": "all" },
},
```

`checkOnSave` is off because HermuxCode does not show errors from language servers yet, so `cargo check` would run for nothing.

## Licenses

rust-analyzer is available under the MIT license or the Apache License 2.0. Both are in the `licenses` folder.
