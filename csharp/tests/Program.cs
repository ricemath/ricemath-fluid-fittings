using System.Globalization;
using System.Reflection;
using System.Text.RegularExpressions;
using RiceMath.FluidFittings;

namespace RiceMath.FluidFittings.Tests;

internal static class Program
{
    // C functions that have no method, each with the reason named in csharp/README.md.
    private static readonly string[] Exceptions = ["error_kind", "error_kind_name"];

    private static readonly List<string> Failures = [];

    private static int Main(string[] args)
    {
        string root = args.Length > 0 ? args[0] : FindRoot();
        Coverage(root);
        Replay(root + "/tests/fixtures/values.tsv", false);
        Replay(root + "/tests/fixtures/values_f32.tsv", true);
        Errors();
        Example();
        RunUncertain(root);
        Threads();
        if (Failures.Count > 0)
        {
            foreach (string failure in Failures.Take(20))
            {
                Console.Error.WriteLine(failure);
            }

            Console.Error.WriteLine($"Tests: {Failures.Count} failures");
            return 1;
        }

        Console.WriteLine("Tests: ok");
        return 0;
    }

    private static string FindRoot()
    {
        string? dir = AppContext.BaseDirectory;
        while (dir is not null && !File.Exists(Path.Combine(dir, "capi/include/ricemath_fluidfittings.h")))
        {
            dir = Path.GetDirectoryName(dir);
        }

        return dir ?? throw new InvalidOperationException("The repository root is not found.");
    }

    private static void Check(bool ok, string message)
    {
        if (!ok)
        {
            Failures.Add(message);
        }
    }

    private static string Pascal(string name) =>
        string.Concat(name.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p[1..]));

    private static MethodInfo? Find(string name, bool single, int count)
    {
        string wanted = Pascal(name);
        if (single && count == 0)
        {
            wanted += "F32";
        }

        return typeof(FluidFittings).GetMethods(BindingFlags.Public | BindingFlags.Static)
            .FirstOrDefault(m => m.Name == wanted
                && m.GetParameters().Length == count
                && (m.ReturnType == typeof(float)) == single);
    }

    private static void Coverage(string root)
    {
        string header = File.ReadAllText(root + "/capi/include/ricemath_fluidfittings.h");
        string readme = File.ReadAllText(root + "/csharp/README.md");
        var names = new HashSet<string>();
        foreach (Match m in Regex.Matches(header, @"rm_fluidfittings_(\w+)\(([^)]*)\);"))
        {
            if (m.Groups[1].Value.EndsWith("_ratio", StringComparison.Ordinal)
                || m.Groups[1].Value.EndsWith("_i64", StringComparison.Ordinal))
            {
                continue; // the forms of this language come with its own task
            }

            names.Add(m.Groups[1].Value);
        }

        Check(names.Count >= 70, "coverage: too few functions in the header: " + names.Count);
        foreach (string name in names)
        {
            string bare = name.EndsWith("_f32", StringComparison.Ordinal) ? name[..^4] : name;
            bool single = bare != name;
            if (Exceptions.Contains(name))
            {
                Check(readme.Contains(Pascal(name)[..1].ToLowerInvariant() + Pascal(name)[1..], StringComparison.Ordinal)
                    || readme.Contains(Pascal(name), StringComparison.Ordinal), "coverage: README names no reason for " + name);
                continue;
            }

            if (name == "version")
            {
                Check(typeof(FluidFittings).GetProperty("Version") is not null, "coverage: no Version property");
                continue;
            }

            int count = ParameterCount(header, name);
            Check(Find(bare, single, count) is not null, "coverage: no C# method for " + name);
        }

        foreach (string name in Exceptions)
        {
            Check(names.Contains(name), "coverage: exception list names an unknown function " + name);
        }
    }

    private static int ParameterCount(string header, string name)
    {
        Match m = Regex.Match(header, @"rm_fluidfittings_" + name + @"\(([^)]*)\);");
        string[] parts = m.Groups[1].Value.Split(',').Select(p => p.Trim()).Where(p => p.Length > 0 && p != "void").ToArray();
        return parts.Count(p => !p.Contains('*', StringComparison.Ordinal));
    }

    private static double Number(string s) => s switch
    {
        "nan" => double.NaN,
        "inf" or "+inf" => double.PositiveInfinity,
        "-inf" => double.NegativeInfinity,
        _ => double.Parse(s, CultureInfo.InvariantCulture),
    };

    private static object[] Convert(MethodInfo m, List<double> args)
    {
        ParameterInfo[] ps = m.GetParameters();
        if (ps.Length != args.Count)
        {
            throw new InvalidOperationException($"{m.Name}: {ps.Length} parameters, {args.Count} arguments");
        }

        var result = new object[ps.Length];
        for (int i = 0; i < ps.Length; i++)
        {
            Type t = ps[i].ParameterType;
            if (t == typeof(Meter))
            {
                result[i] = (Meter)(int)args[i];
            }
            else if (t == typeof(Taps))
            {
                result[i] = (Taps)(int)args[i];
            }
            else if (t == typeof(float))
            {
                result[i] = (float)args[i];
            }
            else
            {
                result[i] = args[i];
            }
        }

        return result;
    }

    private static void Replay(string file, bool single)
    {
        double eps = single ? Math.Pow(2, -23) : Math.Pow(2, -52);
        var last = new Dictionary<string, (double Value, double Bound)>();
        int rows = 0;
        int errorRows = 0;
        // A function that docs/withdrawn.txt names whole (no `[meters]` part) has no replayed row.
        var withdrawn = new HashSet<string>(
            File.ReadLines(Path.Combine(Path.GetDirectoryName(file)!, "..", "..", "docs", "withdrawn.txt"))
                .Select(l => l.Split('\t')[0])
                .Where(n => n.Length > 0 && !n.Contains('[', StringComparison.Ordinal)),
            StringComparer.Ordinal);
        foreach (string line in File.ReadLines(file))
        {
            if (line.StartsWith('#') || line.StartsWith("function\t", StringComparison.Ordinal) || line.Length == 0)
            {
                continue;
            }

            string[] f = line.Split('\t');
            var args = new List<double>();
            for (int i = 1; i < 8; i++)
            {
                if (f[i] != "-")
                {
                    args.Add(Number(f[i]));
                }
            }

            bool nozzleMeter = (f[0] == "mass_flow" || f[0] == "differential_pressure") && args.Count > 0 && args[0] >= 3 && args[0] <= 5;
            if (withdrawn.Contains(f[0]) || nozzleMeter)
            {
                continue;
            }

            string at = $"{Path.GetFileName(file)} {f[0]}[{string.Join(",", args)}]";
            MethodInfo? m = Find(f[0], single, args.Count);
            if (m is null)
            {
                Failures.Add(at + ": no C# method");
                continue;
            }

            rows++;
            double y;
            try
            {
                y = System.Convert.ToDouble(m.Invoke(null, Convert(m, args)), CultureInfo.InvariantCulture);
            }
            catch (TargetInvocationException e) when (e.InnerException is FluidFittingsException x && f[8] != "-")
            {
                errorRows++;
                bool ok = f[8] == "NoValue" ? x.Kind == ErrorKind.NoValue
                    : x.Kind == ErrorKind.InvalidInput && f[8] == "InvalidInput:" + x.Field;
                Check(ok, $"{at}: expected {f[8]}, got {x.Message}");
                continue;
            }
            catch (TargetInvocationException e)
            {
                Failures.Add($"{at}: unexpected {e.InnerException}");
                continue;
            }

            if (f[8] != "-")
            {
                Failures.Add($"{at}: expected {f[8]}, got {y}");
                continue;
            }

            double o = Number(f[9]);
            double bound = Number(f[11]) * eps * Number(f[10]);
            Check(Math.Abs(y - o) <= bound, $"{at}: got {y}, oracle {o}, bound {bound}");
            if (f[12] != "-")
            {
                double x = Number(f[12]);
                Check(Math.Abs(y - x) <= bound + Math.Abs(x - o), $"{at}: got {y}, reference {x}");
            }

            if (f[13] != "-")
            {
                if (last.TryGetValue(f[14], out var prev))
                {
                    double step = f[13] == "up" ? y - prev.Value : prev.Value - y;
                    Check(-step <= 2 * Math.Max(bound, prev.Bound), $"{at}: not {f[13]}: {prev.Value} then {y}");
                }

                last[f[14]] = (y, bound);
            }
        }

        Check(rows >= 1000 && errorRows >= 100, $"{file}: too few rows: {rows}, {errorRows}");
    }

    private static void Errors()
    {
        try
        {
            FluidFittings.ContractionSudden(-0.1, 0.05);
            Failures.Add("errors: no exception");
        }
        catch (FluidFittingsException e)
        {
            Check(e.Kind == ErrorKind.InvalidInput, "errors: kind " + e.Kind);
            Check(e.Field == "d1", "errors: field " + e.Field);
            Check(e.ArgumentPosition == 0, "errors: position " + e.ArgumentPosition);
            Check(e.Reason.Length > 0, "errors: empty reason");
        }

        try
        {
            FluidFittings.MassFlow(Meter.OrificeFlange, 0.1, 0.05, double.NaN, 998.0, 1e-3, 1.0);
            Failures.Add("errors: no exception for NaN");
        }
        catch (FluidFittingsException e)
        {
            Check(e.Kind == ErrorKind.InvalidInput, "errors: NaN kind " + e.Kind);
        }

        Check(FluidFittings.Version.Length > 0, "errors: empty version");
    }

    private static void RunUncertain(string root)
    {
        new UncertainTests(Check).Run(root);
        string readme = File.ReadAllText(root + "/csharp/README.md");
        Check(readme.Contains(UncertainTests.DocExample().Replace("\r", "", StringComparison.Ordinal), StringComparison.Ordinal), "README: uncertain example output differs from the page");
    }

    private static void Example()
    {
        CultureInfo c = CultureInfo.InvariantCulture;
        Check(FluidFittings.CvToK(10.0, 0.05).ToString("F4", c) == "133.5626", "example: CvToK");
        Check(FluidFittings.ExpansionSudden(0.05, 0.1).ToString("F6", c) == "0.562500", "example: ExpansionSudden");
        Check(FluidFittings.MassFlow(Meter.OrificeFlange, 0.1, 0.05, 100.0, 998.0, 1e-3, 1.0).ToString("F4", c) == "0.5630", "example: MassFlow");
    }

    private static void Threads()
    {
        double expected = FluidFittings.PressureDrop(2.0, 998.0, 3.0);
        int bad = 0;
        var threads = new Thread[4];
        for (int t = 0; t < threads.Length; t++)
        {
            threads[t] = new Thread(() =>
            {
                for (int i = 0; i < 20000; i++)
                {
                    if (FluidFittings.PressureDrop(2.0, 998.0, 3.0) != expected)
                    {
                        Interlocked.Increment(ref bad);
                    }

                    try
                    {
                        FluidFittings.ContractionSudden(-1.0, 0.05);
                        Interlocked.Increment(ref bad);
                    }
                    catch (FluidFittingsException e) when (e.Field == "d1")
                    {
                    }
                }
            });
            threads[t].Start();
        }

        foreach (Thread thread in threads)
        {
            thread.Join();
        }

        Check(bad == 0, "threads: " + bad + " wrong results");
    }
}
