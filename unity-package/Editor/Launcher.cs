using System;
using System.Diagnostics;
using System.IO;
using UnityEditor;
using Debug = UnityEngine.Debug;

namespace HermuxCode.Ide
{
    internal static class Launcher
    {
        /// <summary>Opens the project and a file in it, in the window that already shows the project if there is one.</summary>
        public static bool Open(string program, string path, int line, int column)
        {
            var arguments = $"--reuse-window {Quoted(Directory.GetCurrentDirectory())}";
            if (!string.IsNullOrEmpty(path))
                arguments += $" --goto {Quoted(FullPath(path) + Place(line, column))}";

            try
            {
                using (Process.Start(new ProcessStartInfo(program, arguments) { UseShellExecute = false }))
                    return true;
            }
            catch (Exception exception)
            {
                Debug.LogError($"HermuxCode could not be started from {program}. Choose it again under "
                    + $"Preferences > External Tools. {exception.Message}");
                return false;
            }
        }

        /// <summary>Unity passes zero or less for what it does not know.</summary>
        private static string Place(int line, int column)
        {
            return line < 1 ? "" : $":{line}:{Math.Max(column, 1)}";
        }

        /// <summary>Files of packages have paths that only Unity knows.</summary>
        private static string FullPath(string path)
        {
            return Path.GetFullPath(FileUtil.GetPhysicalPath(path));
        }

        private static string Quoted(string argument)
        {
            return $"\"{argument}\"";
        }
    }
}
