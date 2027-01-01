using System.Collections.Generic;
using System.Linq;
using Unity.CodeEditor;

namespace HermuxCode.Ide
{
    /// <summary>
    /// Unity asks the first registered package that recognizes a program. The one for Visual Studio takes every
    /// program with "Code" in its path for Visual Studio Code, and would then start HermuxCode.
    /// </summary>
    internal static class Precedence
    {
        public static void Claim()
        {
            foreach (var path in Programs())
                MoveOthersBehind(path);
        }

        private static IEnumerable<string> Programs()
        {
            var installed = Installation.Find().Select(installation => installation.Path);
            return Installation.TryRecognize(CodeEditor.CurrentEditorInstallation, out var chosen)
                ? installed.Append(chosen.Path)
                : installed;
        }

        private static void MoveOthersBehind(string path)
        {
            var moved = new HashSet<IExternalCodeEditor>();
            var first = CodeEditor.Editor.GetCodeEditorForPath(path);
            while (!(first is HermuxCodeEditor) && moved.Add(first))
            {
                CodeEditor.Unregister(first);
                CodeEditor.Register(first);
                first = CodeEditor.Editor.GetCodeEditorForPath(path);
            }
        }
    }
}
