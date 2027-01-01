using System.Linq;
using System.Reflection;
using UnityEditor;

namespace HermuxCode.Ide.ProjectFiles
{
    /// <summary>
    /// Lets asset postprocessors change generated files, with the same methods that Unity's own packages for code editors call.
    /// </summary>
    internal static class GenerationCallbacks
    {
        private const BindingFlags AnyStatic = BindingFlags.Static | BindingFlags.Public | BindingFlags.NonPublic;

        public static string ChangeProject(string path, string content)
        {
            return Change("OnGeneratedCSProject", path, content);
        }

        public static string ChangeSolution(string path, string content)
        {
            return Change("OnGeneratedSlnSolution", path, content);
        }

        private static string Change(string callback, string path, string content)
        {
            var methods = TypeCache.GetTypesDerivedFrom<AssetPostprocessor>()
                .Select(type => type.GetMethod(callback, AnyStatic, null, new[] { typeof(string), typeof(string) }, null))
                .Where(method => method != null && method.ReturnType == typeof(string));
            return methods.Aggregate(content, (text, method) => (string)method.Invoke(null, new object[] { path, text }));
        }
    }
}
