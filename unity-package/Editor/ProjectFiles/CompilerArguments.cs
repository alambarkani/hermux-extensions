using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using UnityEditor;
using UnityEditor.Compilation;

namespace HermuxCode.Ide.ProjectFiles
{
    /// <summary>What response files such as csc.rsp and the player settings add for the compiler.</summary>
    internal class CompilerArguments
    {
        public string LanguageVersion { get; private set; }
        public string Nullable { get; private set; }
        public bool AllowsUnsafeCode { get; private set; }
        public IReadOnlyList<string> Defines { get; private set; }
        public IReadOnlyList<string> References { get; private set; }

        public static CompilerArguments Of(Assembly assembly)
        {
            var systemFolders = CompilationPipeline.GetSystemAssemblyDirectories(assembly.compilerOptions.ApiCompatibilityLevel);
            var files = assembly.compilerOptions.ResponseFiles
                .Select(file => CompilationPipeline.ParseResponseFile(file, Directory.GetCurrentDirectory(), systemFolders))
                .ToArray();
            var others = files
                .SelectMany(file => file.OtherArguments)
                .Concat(assembly.compilerOptions.AdditionalCompilerArguments ?? Array.Empty<string>())
                .ToArray();
            return new CompilerArguments
            {
                LanguageVersion = Value(others, "langversion"),
                Nullable = Value(others, "nullable"),
                AllowsUnsafeCode = files.Any(file => file.Unsafe),
                Defines = files.SelectMany(file => file.Defines).ToArray(),
                References = files.SelectMany(file => file.FullPathReferences).ToArray(),
            };
        }

        private static string Value(IEnumerable<string> arguments, string name)
        {
            var argument = arguments.LastOrDefault(text => IsNamed(text, name));
            if (argument == null)
                return null;

            var separator = argument.IndexOf(':');
            return separator < 0 ? "enable" : argument.Substring(separator + 1);
        }

        private static bool IsNamed(string argument, string name)
        {
            var text = argument.TrimStart('-', '/');
            return text.Length < argument.Length && text.Split(':')[0].Equals(name, StringComparison.OrdinalIgnoreCase);
        }
    }
}
