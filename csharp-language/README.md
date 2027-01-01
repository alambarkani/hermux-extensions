# C# for HermuxCode

IntelliSense for C# with [csharp-ls](https://github.com/razzmatazz/csharp-language-server), which is included and uses Roslyn, the compiler of .NET:

- Suggestions while typing
- Hints for the parameters of a call
- Types and documentation of what the pointer is on
- Errors and warnings while typing
- Going to definitions in your solution, and finding all references
- Quick fixes and refactorings, such as adding a missing `using`
- Colors by meaning
- Renaming symbols across a solution
- Formatting, which follows your `.editorconfig`

## Requirements

- HermuxCode 0.11.0 or later
- The [.NET 11 SDK](https://dotnet.microsoft.com/download). Projects can still target older versions such as `net8.0`.

The .NET tool `csharp-ls` does not have to be installed.

## Use

Open the folder with the `.sln`, `.slnx` or `.csproj`, not only a single file. csharp-ls starts with the first C# file, loads the projects and restores their packages if necessary. The status bar shows when it is done. Until then, there are few or no suggestions.

## Keys

| Key | Effect |
| --- | --- |
| `Ctrl+Space` | Shows suggestions, which also happens while typing |
| `Enter` or `Tab` | Inserts the selected suggestion |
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

## Settings

**Code Analyzers** on the page of this extension also shows what the analyzers of .NET and of your packages find. It is off at first, because it makes large projects slower.

## Limits

- Types whose namespace is not imported are not suggested. Write the name, then add the `using` with `Ctrl+.`.
- Definitions inside of .NET and of packages do not open, because their source code is not on your computer.
- Refactorings that create or rename files are not supported by HermuxCode yet.
- Razor files (`.razor`, `.cshtml`) are not supported.

## Licenses

csharp-ls is available under the MIT license and is not affiliated with Microsoft. Its license and those of its libraries are in the `licenses` folder.
