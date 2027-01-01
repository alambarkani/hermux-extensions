# HermuxCode package for Unity

Opens scripts and errors from Unity in [HermuxCode](https://github.com/alambarkani/hermux-code) 1.1.0 or later at their line, and writes the C# project files that its C# extension needs. For Unity 6 or later on Windows.

It is optional: Unity also opens scripts in HermuxCode without it, but calls it "Visual Studio Code". The [Unity extension](../unity/README.md#open-scripts-from-unity) explains how.

## Install

1. In the Package Manager of Unity, choose **+ > Install package from git URL** and enter:

   ```text
   https://github.com/alambarkani/hermux-extensions.git?path=/unity-package
   ```

2. Choose **HermuxCode** under **Edit > Preferences > External Tools > External Script Editor**. If it is not listed, **Browse** to `hermux-code.exe`.

The package can stay in the project if others use another editor, because it only works once HermuxCode is chosen.

## C# project files

Every assembly of your own code gets a `.csproj`, and all of them are in one `.slnx`. This covers `Assets`, packages inside of the project and packages from a local folder. Packages from a registry are referenced without a project, so that the C# extension starts quickly. Going to their source code therefore does not work.

The files have the same names as those of Unity's packages for Visual Studio and Rider, and replace them. A `.sln` with the name of the project is deleted, because Unity writes either a `.sln` or a `.slnx`. Choosing another editor writes its files again. `OnGeneratedCSProject` and `OnGeneratedSlnSolution` in asset postprocessors can change them as usual.
