using System.Text.RegularExpressions;

namespace RiceMath.Dimensional.Tests;

// Given each function of the C header, when this test runs, then the function has a C# method
// or a named reason in the section "Functions that C# does not have" of csharp/README.md.
internal static class CoverageTest
{
    internal static string Run(string root)
    {
        string header = File.ReadAllText(Path.Combine(root, "capi", "include", "ricemath_dimensional.h"));
        var names = Regex.Matches(header, @"^(?:int32_t|size_t|const char \*) ?\*?(rm_dimensional_\w+)\(", RegexOptions.Multiline)
            .Select(m => m.Groups[1].Value)
            .ToList();
        Check.That(names.Count > 100, "too few functions in the header: " + names.Count);

        string readme = File.ReadAllText(Path.Combine(root, "csharp", "README.md"));
        int from = readme.IndexOf("## Functions that C# does not have", StringComparison.Ordinal);
        Check.That(from >= 0, "csharp/README.md has no section of functions without a method");
        string section = readme[from..];
        int next = section.IndexOf("\n## Functions\n", StringComparison.Ordinal);
        Check.That(next > 0, "the section of functions without a method has no end");
        section = section[..next];

        var methods = typeof(Dimensional).GetMethods().Select(m => m.Name).ToHashSet();
        var missing = new List<string>();
        int listed = 0;
        foreach (string name in names)
        {
            string short_ = name["rm_dimensional_".Length..];
            // The forms of this language come with its own task.
            if ((short_.EndsWith("_ratio", StringComparison.Ordinal) || short_.EndsWith("_i64", StringComparison.Ordinal))
                && names.Contains(name[..name.LastIndexOf('_')]))
            {
                continue;
            }
            if (short_.EndsWith("_f32", StringComparison.Ordinal))
            {
                short_ = short_[..^4];
            }

            if (methods.Contains(Check.Pascal(short_)))
            {
                continue;
            }

            if (section.Contains("`" + name + "`", StringComparison.Ordinal))
            {
                listed++;
                continue;
            }

            missing.Add(name);
        }

        Check.That(missing.Count == 0, "no method and no reason for: " + string.Join(", ", missing));
        return names.Count + " functions covered, " + listed + " with a named reason";
    }
}
