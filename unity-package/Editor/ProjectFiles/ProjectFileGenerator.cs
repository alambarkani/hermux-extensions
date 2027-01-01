using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Xml.Linq;
using UnityEditor.Compilation;
using UnityEditor.PackageManager;
using PackageInfo = UnityEditor.PackageManager.PackageInfo;

namespace HermuxCode.Ide.ProjectFiles
{
    /// <summary>
    /// Writes a C# project for every assembly that can be edited in this Unity project, and a solution for all of them.
    /// Other assemblies are only referenced, which keeps language servers fast.
    /// </summary>
    internal class ProjectFileGenerator
    {
        private static readonly string[] ProjectChangingTypes = { ".asmdef", ".asmref", ".rsp", ".dll" };

        private static string ProjectFolder => Directory.GetCurrentDirectory();
        private static string SolutionPath => Path.Combine(ProjectFolder, Path.GetFileName(ProjectFolder) + ".slnx");

        public static bool IsSource(string path)
        {
            return path.EndsWith(".cs", StringComparison.OrdinalIgnoreCase) || ChangesProjects(path);
        }

        public static bool ChangesProjects(string path)
        {
            return ProjectChangingTypes.Contains(Path.GetExtension(path), StringComparer.OrdinalIgnoreCase);
        }

        public void GenerateIfMissing()
        {
            if (!File.Exists(SolutionPath))
                Generate();
        }

        public void Generate()
        {
            var assemblies = CompilationPipeline.GetAssemblies(AssembliesType.Editor).Where(IsEditable).ToArray();
            var names = new HashSet<string>(assemblies.Select(assembly => assembly.name));
            foreach (var assembly in assemblies)
            {
                var path = Path.Combine(ProjectFolder, ProjectFile.NameFor(assembly));
                Write(path, ProjectFile.Describe(assembly, names), GenerationCallbacks.ChangeProject);
            }

            var projects = assemblies.Select(assembly => new XElement("Project", new XAttribute("Path", ProjectFile.NameFor(assembly))));
            Write(SolutionPath, new XElement("Solution", projects), GenerationCallbacks.ChangeSolution);
            // Unity's own package writes either format, and two solutions would contradict each other.
            File.Delete(Path.ChangeExtension(SolutionPath, ".sln"));
        }

        /// <summary>Packages from a registry cannot be changed. Those inside of the project or in a local folder can.</summary>
        private static bool IsEditable(Assembly assembly)
        {
            if (assembly.sourceFiles.Length == 0)
                return false;

            var package = PackageInfo.FindForAssetPath(assembly.sourceFiles[0]);
            return package == null || package.source == PackageSource.Embedded || package.source == PackageSource.Local;
        }

        /// <summary>Leaves files alone that stay the same, because language servers load changed projects again.</summary>
        private static void Write(string path, XElement content, Func<string, string, string> change)
        {
            var text = change(path, content.ToString());
            if (!File.Exists(path) || File.ReadAllText(path) != text)
                File.WriteAllText(path, text);
        }
    }
}
