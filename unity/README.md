# Unity for HermuxCode

Unity calls methods such as `Update` by their name, which the C# compiler knows nothing about. This extension adds them:

- Suggestions for messages, which insert the whole method with its parameters
- Explanations under the pointer, with a link to the documentation of Unity

It knows the messages of `MonoBehaviour`, `ScriptableObject`, `Editor`, `EditorWindow`, `ScriptableWizard`, `StateMachineBehaviour` and `AssetPostprocessor`, and only suggests those of the class that you are in.

## Requirements

- HermuxCode 1.1.0 or later
- The **C#** extension for everything else, such as the names in your code, errors and definitions. Install it as well.

## Open scripts from Unity

This needs a package in your Unity project, for Unity 6 or later on Windows:

1. In Unity, open **Window > Package Manager** (in newer versions **Window > Package Management > Package Manager**), then **+ > Install package from git URL**, and enter:

   ```text
   https://github.com/alambarkani/hermux-extensions.git?path=/unity-package
   ```

2. Choose **HermuxCode** under **Edit > Preferences > External Tools > External Script Editor**.

Scripts and errors in the Console then open in HermuxCode at their line, in the window that already shows the project. The package also writes the C# project files that the C# extension needs, so open a script from Unity once before you expect suggestions.

## Use

Type the beginning of a message where a method could start, such as `OnCol`, and press `Enter`. What you have already typed stays: after `private void`, only the rest is added. Messages that the class already handles are not suggested.

## Limits

- If a class derives from one of your own in another file, the extension assumes that it leads to `MonoBehaviour`.
- Messages that only some packages send, such as those for networking, are missing.
- There is no debugger.

Unity is a trademark of Unity Technologies, which is not affiliated with this extension.
