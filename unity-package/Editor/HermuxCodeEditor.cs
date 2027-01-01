using System;
using System.IO;
using System.Linq;
using HermuxCode.Ide.ProjectFiles;
using Unity.CodeEditor;
using UnityEditor;
using UnityEditor.MPE;
using UnityEngine;

namespace HermuxCode.Ide
{
    /// <summary>Lets HermuxCode be chosen under Preferences > External Tools.</summary>
    [InitializeOnLoad]
    public class HermuxCodeEditor : IExternalCodeEditor
    {
        private static readonly string[] FileTypesAroundScripts = { "asmdef", "asmref", "rsp", "tss", "json", "md" };

        private readonly ProjectFileGenerator _projectFiles = new ProjectFileGenerator();

        static HermuxCodeEditor()
        {
            var isMainProcess = ProcessService.level == ProcessLevel.Main && !AssetDatabase.IsAssetImportWorkerProcess();
            if (!isMainProcess)
                return;

            CodeEditor.Register(new HermuxCodeEditor());
            Precedence.Claim();
        }

        public CodeEditor.Installation[] Installations => Installation.Find().ToArray();

        public bool TryGetInstallationForPath(string editorPath, out CodeEditor.Installation installation)
        {
            return Installation.TryRecognize(editorPath, out installation);
        }

        public void Initialize(string editorInstallationPath)
        {
        }

        public void OnGUI()
        {
            EditorGUILayout.LabelField("C# project files for your own code, without packages from a registry");
            if (GUILayout.Button("Regenerate project files", GUILayout.Width(200)))
                _projectFiles.Generate();
        }

        public void SyncAll()
        {
            AssetDatabase.Refresh();
            _projectFiles.Generate();
        }

        public void SyncIfNeeded(
            string[] addedFiles, string[] deletedFiles, string[] movedFiles, string[] movedFromFiles, string[] importedFiles)
        {
            var relocated = addedFiles.Concat(deletedFiles).Concat(movedFiles).Concat(movedFromFiles);
            if (relocated.Any(ProjectFileGenerator.IsSource) || importedFiles.Any(ProjectFileGenerator.ChangesProjects))
                _projectFiles.Generate();
        }

        /// <summary>Without a path, only the project is opened. Returning false leaves the file to other programs.</summary>
        public bool OpenProject(string path, int line, int column)
        {
            if (!string.IsNullOrEmpty(path) && !IsText(path))
                return false;

            _projectFiles.GenerateIfMissing();
            return Launcher.Open(CodeEditor.CurrentEditorInstallation, path, line, column);
        }

        private static bool IsText(string path)
        {
            var type = Path.GetExtension(path).TrimStart('.');
            return FileTypesAroundScripts
                .Concat(EditorSettings.projectGenerationBuiltinExtensions)
                .Concat(EditorSettings.projectGenerationUserExtensions)
                .Contains(type, StringComparer.OrdinalIgnoreCase);
        }
    }
}
