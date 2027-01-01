using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Xml.Linq;
using UnityEditor;
using UnityEditor.Compilation;

namespace HermuxCode.Ide.ProjectFiles
{
    /// <summary>The C# project of an assembly. It describes the code to language servers, while Unity still compiles it.</summary>
    internal static class ProjectFile
    {
        private const string Sdk = "Microsoft.NET.Sdk";
        // Unity sets serialized fields that the compiler believes to be unused.
        private const string WarningsAboutSerializedFields = "0169;0649";
        private const string ConflictingReferenceVersions = "MSB3277";
        // MSBuild searches for default items even though they are disabled. Without this, every
        // assembly makes it go through the whole Unity project, including Library.
        private const string Everything = "**/*";

        public static string NameFor(Assembly assembly)
        {
            return assembly.name + ".csproj";
        }

        /// <param name="assembly">The assembly to describe.</param>
        /// <param name="projectNames">The assemblies that have a project as well.</param>
        public static XElement Describe(Assembly assembly, ICollection<string> projectNames)
        {
            var arguments = CompilerArguments.Of(assembly);
            return new XElement("Project",
                OutputFolders(),
                Import("Sdk.props"),
                CompilerSettings(assembly, arguments),
                Items("Compile", assembly.sourceFiles),
                Items("Analyzer", assembly.compilerOptions.RoslynAnalyzerDllPaths),
                Items("AdditionalFiles", assembly.compilerOptions.RoslynAdditionalFilePaths),
                References(assembly, arguments, projectNames),
                Import("Sdk.targets"));
        }

        /// <summary>These have to be known before the SDK is imported. Unity never looks into this folder.</summary>
        private static XElement OutputFolders()
        {
            return new XElement("PropertyGroup",
                new XElement("BaseIntermediateOutputPath", @"Library\HermuxCode\obj\$(MSBuildProjectName)\"),
                new XElement("BaseOutputPath", @"Library\HermuxCode\bin\$(MSBuildProjectName)\"));
        }

        private static XElement CompilerSettings(Assembly assembly, CompilerArguments arguments)
        {
            return new XElement("PropertyGroup",
                // Any framework will do, because Unity names all assemblies itself.
                new XElement("TargetFramework", "netstandard2.1"),
                new XElement("DisableImplicitFrameworkReferences", true),
                new XElement("NoStdLib", true),
                new XElement("NoConfig", true),
                new XElement("EnableDefaultItems", false),
                new XElement("DefaultItemExcludes", Everything),
                new XElement("GenerateAssemblyInfo", false),
                new XElement("GenerateTargetFrameworkAttribute", false),
                new XElement("AssemblyName", assembly.name),
                new XElement("RootNamespace", assembly.rootNamespace),
                new XElement("LangVersion", arguments.LanguageVersion ?? assembly.compilerOptions.LanguageVersion),
                new XElement("Nullable", arguments.Nullable ?? "disable"),
                new XElement("AllowUnsafeBlocks", assembly.compilerOptions.AllowUnsafeCode || arguments.AllowsUnsafeCode),
                new XElement("DefineConstants", string.Join(";", assembly.defines.Concat(arguments.Defines).Distinct())),
                new XElement("NoWarn", WarningsAboutSerializedFields),
                new XElement("MSBuildWarningsAsMessages", ConflictingReferenceVersions));
        }

        private static XElement References(Assembly assembly, CompilerArguments arguments, ICollection<string> projectNames)
        {
            var projects = assembly.assemblyReferences.Where(reference => projectNames.Contains(reference.name));
            var files = assembly.assemblyReferences
                .Where(reference => !projectNames.Contains(reference.name))
                .Select(reference => reference.outputPath)
                .Concat(assembly.compiledAssemblyReferences)
                .Concat(arguments.References)
                .Distinct();
            return new XElement("ItemGroup",
                files.Select(file => new XElement("Reference",
                    new XAttribute("Include", Path.GetFileNameWithoutExtension(file)),
                    new XElement("HintPath", FullPath(file)),
                    new XElement("Private", false))),
                projects.Select(project => new XElement("ProjectReference", new XAttribute("Include", NameFor(project)))));
        }

        private static XElement Items(string kind, IEnumerable<string> files)
        {
            var items = files.Select(file => new XElement(kind, new XAttribute("Include", FullPath(file))));
            return new XElement("ItemGroup", items);
        }

        private static XElement Import(string part)
        {
            return new XElement("Import", new XAttribute("Project", part), new XAttribute("Sdk", Sdk));
        }

        private static string FullPath(string file)
        {
            return Path.GetFullPath(FileUtil.GetPhysicalPath(file));
        }
    }
}
