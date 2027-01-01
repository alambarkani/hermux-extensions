# HermuxCode Extensions

The official extensions for [HermuxCode](https://github.com/alambarkani/hermux-code). Install them in its Extensions view (`Ctrl+Shift+X`), which gets them from the [marketplace](https://github.com/alambarkani/hermux-marketplace).

| Extension | What it adds |
| --- | --- |
| [C#](csharp-language) | Suggestions, parameter hints, explanations, errors, quick fixes, formatting, definitions, references, colors by meaning and renaming with csharp-ls, which is included. Needs the .NET 11 SDK |
| [Discord Presence](discord-presence) | Shows what you are working on in your Discord profile |
| [Rust](rust-language) | Suggestions, parameter hints, explanations, errors, quick fixes, formatting, definitions, references, colors by meaning and renaming with rust-analyzer, which is included |
| [Unity](unity) | Suggests and explains the messages that Unity sends to scripts. Its [package](unity-package) opens scripts from Unity |

## Develop

Every extension has a folder of its own, named with lowercase letters, digits and hyphens. The [documentation of HermuxCode](https://github.com/alambarkani/hermux-code/blob/main/docs/extensions.md) describes what belongs into its `extension.ron`.

`unity-package` is not an extension, but a package for Unity. Projects get it straight from this repository, so a new version is published as soon as it is pushed. Raise the `version` in its `package.json` for that.

Programs that an extension brings along have their source in `programs`, in a folder with the name of the extension. This builds them into the `bin` folders of the extensions, which Git ignores:

```powershell
.\build.ps1
```

The Rust extension includes the official release of rust-analyzer. This downloads it into the `bin` folder, and names the release and its checksum:

```powershell
.\bundle-rust-analyzer.ps1
```

The C# extension includes the official release of csharp-ls from NuGet in the same way:

```powershell
.\bundle-csharp-ls.ps1
```

The file type logos of Discord Presence are drawn from the icons of HermuxCode. After these change, run `programs\discord-presence\make-logos.ps1` with a clone of `hermux-code` next to this repository.

To try an extension without publishing it, link its folder into the extensions folder of HermuxCode, here for `rust-language`:

```powershell
New-Item -ItemType Junction -Path "$env:APPDATA\HermuxCode-egui\extensions\rust-language" -Target "$PWD\rust-language"
```

Run **Extensions: Reload Extensions** in the command palette after each change.

## Publish

This repository holds the sources. Editors only see what has been copied to the marketplace:

1. Raise the `version` in `extension.ron`, run `build.ps1`, `bundle-rust-analyzer.ps1` or `bundle-csharp-ls.ps1` if the extension has a `bin` folder, and commit the change here.
2. In a clone of the marketplace next to this repository, run:

   ```powershell
   cargo run --manifest-path tool/Cargo.toml -- add ..\hermux-extensions\rust-language
   ```

3. Commit and push the marketplace.

## License

[MIT](LICENSE). What the extensions contain from others has licenses of its own: [rust-analyzer](rust-language/licenses), [csharp-ls](csharp-language/licenses) and its libraries, the libraries in [Discord Presence](discord-presence/licenses/THIRD-PARTY-NOTICES.txt) and [Unity](unity/licenses/THIRD-PARTY-NOTICES.txt), and the [file type logos](programs/discord-presence/logos/LICENSE.txt) of Discord Presence.
