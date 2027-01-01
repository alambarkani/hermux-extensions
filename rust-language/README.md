# Rust for HermuxCode

IntelliSense for Rust with [rust-analyzer](https://rust-analyzer.github.io/), which is included:

- Suggestions while typing, which also add missing imports
- Hints for the parameters of a call
- Types and documentation of what the pointer is on
- Errors and warnings, while typing and from `cargo check` after saving
- Going to definitions, also in dependencies and the standard library
- Colors by meaning
- Renaming symbols across a project
- Formatting with `rustfmt`, quick fixes and refactorings, and finding all references, with HermuxCode 0.11.0 or later

## Requirements

- Windows with a 64-bit Intel or AMD processor
- [Rust](https://rustup.rs/) with `cargo`, which rust-analyzer needs to load projects
- Recommended: the sources of the standard library, to understand types such as `Vec`. Without them, their names look like mistakes and some symbols may not be found:

  ```powershell
  rustup component add rust-src
  ```

- For formatting: `rustfmt`, which rustup installs by default. Otherwise:

  ```powershell
  rustup component add rustfmt
  ```

The rustup component `rust-analyzer` is not needed.

## Use

Open the folder with the `Cargo.toml`, not only a single file. rust-analyzer starts with the first Rust file and needs a moment to load the project, longer for large ones. Until then, there are few or no suggestions, and renaming answers "No references found at position", "content modified" or "The language server found nothing to change." and changes nothing. Try again shortly after.

## Keys

| Key | Effect |
| --- | --- |
| `Ctrl+Space` | Shows suggestions, which also happens while typing |
| `Enter` or `Tab` | Inserts the selected suggestion |
| `Tab` | Goes to the next parameter of an inserted call |
| `Ctrl+Shift+Space` | Shows the parameters of the call around the cursor |
| `Ctrl+K Ctrl+I` | Explains the symbol at the cursor |
| `F12` or `Ctrl` and a click | Goes to the definition of a symbol |
| `F8` or `Shift+F8` | Goes to the next or previous problem in the file |
| `Ctrl+Shift+M` | Lists the problems of the project |
| `F2` | Renames the symbol at the cursor |
| `Shift+F12` | Lists all references to the symbol at the cursor |
| `Ctrl+.` | Shows quick fixes and refactorings for the cursor or the selection |
| `Shift+Alt+F` | Formats the file. **Format on Save** in the settings does it whenever you save |
| `Escape` | Closes what is open |

## Colors

rust-analyzer tells which words are methods, macros, parameters and so on, and the theme of HermuxCode colors them. Names that it cannot find have the plain text color. This can include code that is left out for your system, such as after `#[cfg(target_os = "linux")]`. While a project loads, the colors only go by the look of the code.

## Settings

`initialization_options` in `extension.ron` takes the [settings of rust-analyzer](https://rust-analyzer.github.io/book/configuration.html) without the `rust-analyzer.` prefix, nested by their dots. An update replaces the file, so note your changes. For example, `rust-analyzer.cargo.features` becomes:

```ron
initialization_options: {
    "checkOnSave": true,
    "cargo": { "features": "all" },
},
```

`checkOnSave` runs `cargo check` after saving, which finds everything that the compiler does. In a large project this can take a while, and other `cargo` commands wait for it. Set it to `false` to only see what rust-analyzer finds by itself.

## Licenses

rust-analyzer is available under the MIT license or the Apache License 2.0. Both are in the `licenses` folder.
