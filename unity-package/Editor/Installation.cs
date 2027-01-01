using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using Unity.CodeEditor;

namespace HermuxCode.Ide
{
    internal static class Installation
    {
        private const string ProgramName = "hermux-code";

        public static IEnumerable<CodeEditor.Installation> Find()
        {
            var programs = Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);
            var path = Path.Combine(programs, "Programs", "HermuxCode-egui", ProgramName + ".exe");
            return new[] { path }.Where(File.Exists).Select(Describe);
        }

        public static bool TryRecognize(string path, out CodeEditor.Installation installation)
        {
            var isHermuxCode = !string.IsNullOrEmpty(path)
                && string.Equals(Path.GetFileNameWithoutExtension(path), ProgramName, StringComparison.OrdinalIgnoreCase)
                && File.Exists(path);
            installation = isHermuxCode ? Describe(path) : default;
            return isHermuxCode;
        }

        private static CodeEditor.Installation Describe(string path)
        {
            return new CodeEditor.Installation { Name = "HermuxCode", Path = path };
        }
    }
}
