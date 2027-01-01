# Unity for HermuxCode

Unity calls methods such as `Update` by their name, which the C# compiler knows nothing about. This extension adds them:

- Suggestions for messages, which insert the whole method with its parameters
- Explanations under the pointer, with a link to the documentation of Unity
- `.meta` files and the generated `.csproj`, `.sln` and `.slnx` files are left out of the explorer, quick open and the search. **Show Hidden Files** in the settings lists them again.
- Renaming or deleting a file or folder in the explorer takes its `.meta` file along, so scenes and prefabs keep their links.

It knows the messages of `MonoBehaviour`, `ScriptableObject`, `Editor`, `EditorWindow`, `ScriptableWizard`, `StateMachineBehaviour` and `AssetPostprocessor`, and only suggests those of the class that you are in.

## Requirements

- HermuxCode 1.2.0 or later
- The **C#** extension for everything else, such as the names in your code, errors and definitions. Install it as well.

## Open scripts from Unity

1. In Unity, open **Edit > Preferences > External Tools**.
2. Under **External Script Editor**, choose **Browse** and then `hermux-code.exe`, which is in `%LOCALAPPDATA%\Programs\HermuxCode-egui`. Unity shows it as "Visual Studio Code", because its own package for code editors takes HermuxCode for it.
3. Below, leave only **Embedded packages** and **Local packages** checked, and choose **Regenerate project files**. Every other box adds projects that the C# extension has to load first. Check **Registry packages** if you want to go to definitions inside of Unity's packages. Loading can then take more than a minute.

Scripts and errors in the Console then open in HermuxCode at their line, in the window that already shows the project.

This needs Unity's package **Visual Studio Editor**, which new projects contain, and the C# extension 0.2.0 or later. The [package for HermuxCode](https://github.com/alambarkani/hermux-extensions/tree/main/unity-package) is optional: Unity then shows the right name, and leaves registry packages out by itself.

## Use

Type the beginning of a message where a method could start, such as `OnCol`, and press `Enter`. What you have already typed stays: after `private void`, only the rest is added. Messages that the class already handles are not suggested.

## Limits

- If a class derives from one of your own in another file, the extension assumes that it leads to `MonoBehaviour`.
- Messages that only some packages send, such as those for networking, are missing.
- There is no debugger.

Unity is a trademark of Unity Technologies, which is not affiliated with this extension.
