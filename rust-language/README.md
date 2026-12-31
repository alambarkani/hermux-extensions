# Rust for HermuxCode

Connects Rust files to [rust-analyzer](https://rust-analyzer.github.io/). HermuxCode uses it to rename symbols (`F2`) across a project.

## Install

Needs a HermuxCode that reads `extension.ron`, which is newer than 0.2.0.

1. Install rust-analyzer and the standard library sources:

   ```powershell
   rustup component add rust-analyzer rust-src
   ```

   Check it with `rust-analyzer --version`. The file `rust-analyzer.exe` alone proves nothing, because rustup also creates it when the component is missing.

2. Open the Extensions view of HermuxCode (`Ctrl+Shift+X`) and install **Rust** from the marketplace.

Open the folder with the `Cargo.toml`, not only a single file. rust-analyzer starts with the first Rust file and needs a moment to load the project, longer for large ones. Until then, renaming answers "No references found at position", "content modified" or "The language server found nothing to change." and changes nothing. Try again shortly after.

## Settings

`initialization_options` in `extension.ron` takes the [settings of rust-analyzer](https://rust-analyzer.github.io/book/configuration.html) without the `rust-analyzer.` prefix, nested by their dots. An update replaces the file, so note your changes. For example, `rust-analyzer.cargo.features` becomes:

```ron
initialization_options: {
    "checkOnSave": false,
    "cargo": { "features": "all" },
},
```

`checkOnSave` is off because HermuxCode does not show errors from language servers yet, so `cargo check` would run for nothing.

## Develop

To try changes without publishing them, link this folder into the extensions folder of HermuxCode and run **Extensions: Reload Extensions** after each change:

```powershell
New-Item -ItemType Junction -Path "$env:APPDATA\HermuxCode-egui\extensions\rust-language" -Target $PWD
```
