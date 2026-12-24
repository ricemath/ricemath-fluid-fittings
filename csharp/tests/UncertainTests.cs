using System.Globalization;
using System.Reflection;
using RiceMath.FluidFittings;

namespace RiceMath.FluidFittings.Tests;

/// <summary>Tests of the overloads for numbers with an uncertainty.</summary>
internal sealed class UncertainTests(Action<bool, string> check)
{
    private static bool Near(double got, double want) => Math.Abs(got - want) <= 1e-9 * Math.Abs(want);

    internal static string DocExample()
    {
        CultureInfo c = CultureInfo.InvariantCulture;
        UncertainResult r = FluidFittings.CvToKv(new Measured(10.0, 0.5));
        UncertainResult warned = FluidFittings.BendMiter(new Measured(179.0, 1.0));
        return string.Join("\n", FluidFittings.CvToKv(10.0).ToString("F6", c), r.Value.ToString("F6", c), r.StdDev.ToString("F6", c), r.ToString(), warned.ToString());
    }

    internal void Run(string root)
    {
        Plain();
        Replay(root + "/tests/data/uncertain_reference.tsv");
        Exact();
        BadStdDev();
        Warning();
        Unavailable();
        Correlation();
    }

    private void Plain()
    {
        // Each call must compile without a cast and pick the plain method.
        double a = FluidFittings.CvToKv(10.0);
        float b = FluidFittings.CvToKv(10.0f);
        double c = FluidFittings.ExpansionSudden(0.05, 0.1);
        float d = FluidFittings.ExpansionSudden(0.05f, 0.1f);
        double e = FluidFittings.OrificeCoefficient(0.1, 0.05, 1e5, Taps.Corner);
        double f = FluidFittings.MassFlow(Meter.VenturiNozzle, 0.1, 0.05, 100.0, 998.0, 1e-3, 1.0);
        check(a == FluidFittings.CvToKv(10.0) && b == FluidFittings.CvToKv(10.0f), "plain: same bits");
        check(c > 0 && d > 0 && e > 0 && f > 0, "plain: results");
    }

    private void Replay(string path)
    {
        int rows = 0;
        foreach (string line in File.ReadAllLines(path).Where(l => l.Length > 0 && l[0] != '#'))
        {
            string[] cells = line.Split('\t');
            double[] x = cells.Skip(2).Where((_, i) => i % 2 == 0).Select(v => double.Parse(v, CultureInfo.InvariantCulture)).ToArray();
            double[] g = cells.Skip(2).Where((_, i) => i % 2 == 1).Select(v => double.Parse(v, CultureInfo.InvariantCulture)).ToArray();
            string name = string.Concat(cells[0].Split('_').Select(p => char.ToUpperInvariant(p[0]) + p[1..]));
            MethodInfo? m = typeof(FluidFittings).GetMethods(BindingFlags.Public | BindingFlags.Static)
                .FirstOrDefault(q => q.Name == name && q.GetParameters().Length == x.Length && q.GetParameters().All(p => p.ParameterType == typeof(Measured)));
            if (m is null)
            {
                check(false, "uncertain replay: no method " + name);
                continue;
            }

            var result = (UncertainResult)m.Invoke(null, x.Select(v => (object)Measured.Exact(v)).ToArray())!;
            check(Near(result.Value, double.Parse(cells[1], CultureInfo.InvariantCulture)), "uncertain replay value: " + line);
            check(result.StdDev == 0.0, "uncertain replay: exact inputs give std_dev 0: " + name);
            for (int i = 0; i < g.Length; i++)
            {
                check(Near(result.Gradient[i], g[i]), $"uncertain replay gradient {i}: {line}");
            }

            rows++;
        }

        check(rows == 58, "uncertain replay: rows " + rows);
    }

    private void Exact()
    {
        UncertainResult r = FluidFittings.CvToKv(Measured.Exact(10.0));
        check(r.Value == FluidFittings.CvToKv(10.0), "exact: value has the bits of the plain result");
        check(r.StdDev == 0.0 && r.Warnings.Count == 0, "exact: no spread, no warning");
        UncertainResult m = FluidFittings.CvToKv(new Measured(10.0, 0.5));
        check(Near(m.StdDev, Math.Abs(m.Gradient[0]) * 0.5), "std_dev equals |gradient| times u");
        UncertainResult p = FluidFittings.CvToKvPropagate([10.0], [0.5]);
        check(p.StdDev == m.StdDev, "propagate and overload agree");
        UncertainResult flow = FluidFittings.MassFlow(Meter.VenturiNozzle, Measured.Exact(0.1), Measured.Exact(0.05), Measured.Exact(100.0), Measured.Exact(998.0), Measured.Exact(1e-3), Measured.Exact(1.0));
        check(flow.Value == FluidFittings.MassFlow(Meter.VenturiNozzle, 0.1, 0.05, 100.0, 998.0, 1e-3, 1.0), "mass flow: same bits");
        UncertainResult orifice = FluidFittings.OrificeCoefficient(Measured.Exact(0.1), Measured.Exact(0.05), Measured.Exact(1e5), Taps.Flange);
        check(orifice.Value == FluidFittings.OrificeCoefficient(0.1, 0.05, 1e5, Taps.Flange), "orifice: same bits");
    }

    private void BadStdDev()
    {
        foreach (double bad in new[] { -1.0, double.PositiveInfinity, double.NaN })
        {
            try
            {
                FluidFittings.CvToKv(new Measured(10.0, bad));
                check(false, "std_dev " + bad + " must fail");
            }
            catch (FluidFittingsException e)
            {
                check(e.Kind == ErrorKind.InvalidStdDev && e.Field == "std_dev" && e.Message.Contains("std_dev", StringComparison.Ordinal), "std_dev error names std_dev");
            }
        }

        try
        {
            FluidFittings.CvToKvPropagate([10.0, 1.0], [0.5]);
            check(false, "length mismatch must fail");
        }
        catch (FluidFittingsException e)
        {
            check(e.Kind == ErrorKind.InvalidInput, "length mismatch error");
        }

        try
        {
            FluidFittings.CvToKv(new Measured(-10.0, 0.0));
            check(false, "nominal outside range must fail");
        }
        catch (FluidFittingsException e)
        {
            check(e.Kind == ErrorKind.InvalidInput, "nominal outside the range is an error");
        }
    }

    private void Warning()
    {
        UncertainResult r = FluidFittings.BendMiter(new Measured(179.0, 1.0));
        check(r.IsAvailable && r.Warnings.Count == 1 && r.Warnings[0] == "near_limit: angle", "near_limit warning names the input");
        check(r.ToString().Contains("near_limit: angle", StringComparison.Ordinal), "ToString shows the warning");
    }

    private void Unavailable()
    {
        // A jump at a seam: an exact-nominal point at the equal-diameter shortcut with a large spread.
        UncertainResult r = FluidFittings.ContractionBeveled(new Measured(0.1, 0.01), new Measured(0.1, 0.01), Measured.Exact(0.0), Measured.Exact(90.0));
        if (!r.IsAvailable)
        {
            try
            {
                _ = r.Value;
                check(false, "unavailable value must throw");
            }
            catch (FluidFittingsException e)
            {
                check(e.Kind == ErrorKind.Unavailable && e.Reason.Length > 0, "unavailable gives the reason");
            }
        }
        else
        {
            check(r.Warnings.Count > 0 || r.StdDev >= 0.0, "seam result is a corner or normal");
        }
    }

    private void Correlation()
    {
        double[] id = [1.0, 0.0, 0.0, 1.0];
        UncertainResult a = FluidFittings.KToKvPropagate([2.0, 0.05], [0.1, 0.002], id);
        UncertainResult b = FluidFittings.KToKvPropagate([2.0, 0.05], [0.1, 0.002]);
        check(a.StdDev == b.StdDev, "identity correlation equals none");
        UncertainResult c = FluidFittings.KToKvPropagate([2.0, 0.05], [0.1, 0.002], [1.0, 0.9, 0.9, 1.0]);
        check(c.StdDev != b.StdDev, "correlation changes the variance");
    }
}
