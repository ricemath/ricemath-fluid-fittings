using System.Globalization;
using System.Runtime.InteropServices;

namespace RiceMath.FluidFittings;

/// <summary>A measured number: a value and its standard deviation (same unit as the value).</summary>
/// <param name="Value">The nominal value.</param>
/// <param name="StdDev">The standard deviation; 0 is an exact input.</param>
public readonly record struct Measured(double Value, double StdDev)
{
    /// <summary>An exact input: standard deviation 0.</summary>
    public static Measured Exact(double x) => new(x, 0.0);

    /// <summary>Throws when the standard deviation is negative, infinite or NaN.</summary>
    public void Check()
    {
        if (!(StdDev >= 0.0) || double.IsInfinity(StdDev))
        {
            throw new FluidFittingsException(ErrorKind.InvalidStdDev, "std_dev", -1, "std_dev must be finite and not negative", null, null, null, null, StdDev);
        }
    }
}

/// <summary>The result of a call with measured inputs. Read Value, StdDev and Gradient only when IsAvailable is true.</summary>
public sealed record UncertainResult
{
    private readonly double value;
    private readonly double stdDev;
    private readonly double[] gradient;
    private readonly string? unavailable;

    internal UncertainResult(double value, double stdDev, double[] gradient, IReadOnlyList<string> warnings, string? unavailable)
    {
        this.value = value;
        this.stdDev = stdDev;
        this.gradient = gradient;
        Warnings = warnings;
        this.unavailable = unavailable;
    }

    /// <summary>True when the output has a value; false for a jump at a seam.</summary>
    public bool IsAvailable => unavailable is null;

    /// <summary>The warnings, for example near_limit with the name of the input. Empty when there is none.</summary>
    public IReadOnlyList<string> Warnings { get; }

    /// <summary>The value; it has the same bits as the plain result. Throws when the output is unavailable.</summary>
    public double Value => IsAvailable ? value : throw Missing();

    /// <summary>The standard deviation of the output. Throws when the output is unavailable.</summary>
    public double StdDev => IsAvailable ? stdDev : throw Missing();

    /// <summary>The partial derivatives with respect to each real input, in the order of the call. Throws when the output is unavailable.</summary>
    public IReadOnlyList<double> Gradient => IsAvailable ? gradient : throw Missing();

    private FluidFittingsException Missing() =>
        new(ErrorKind.Unavailable, "", -1, unavailable ?? "", null, null, null, null, null);

    /// <summary>The result as text, then each warning.</summary>
    public override string ToString()
    {
        string head = IsAvailable
            ? string.Create(CultureInfo.InvariantCulture, $"{value:G7} +/- {stdDev:G7}")
            : "UNAVAILABLE: " + unavailable;
        return Warnings.Count == 0 ? head : head + " (" + string.Join("; ", Warnings) + ")";
    }
}

public static partial class FluidFittings
{
    private delegate int PropagateFunction(double[] value, double[] stdDev, double[]? corr, out double outValue, out double outStdDev, out int note, double[] grad, ref ErrorDetail detail);

    private static FluidFittingsException BadInput(string field, string reason, ulong? expected, ulong? found) =>
        new(ErrorKind.InvalidInput, field, -1, reason, expected, found, null, null, null);

    private static UncertainResult Propagate(PropagateFunction call, string[] names, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation)
    {
        int n = names.Length;
        if (value.Length != n)
        {
            throw BadInput("value", "one value for each real input", (ulong)n, (ulong)value.Length);
        }

        if (stdDev.Length != n)
        {
            throw BadInput("std_dev", "one std_dev for each real input", (ulong)n, (ulong)stdDev.Length);
        }

        if (!correlation.IsEmpty && correlation.Length != n * n)
        {
            throw BadInput("correlation", "n by n values, row-major", (ulong)(n * n), (ulong)correlation.Length);
        }

        for (int i = 0; i < n; i++)
        {
            new Measured(value[i], stdDev[i]).Check();
        }

        double[] grad = new double[n];
        ErrorDetail detail = default;
        int status = call(value.ToArray(), stdDev.ToArray(), correlation.IsEmpty ? null : correlation.ToArray(), out double outValue, out double outStdDev, out int note, grad, ref detail);
        if (status != 0)
        {
            FluidFittingsException error = FluidFittingsException.From(status, in detail);
            throw error.Field == "std_dev" ? new FluidFittingsException(ErrorKind.InvalidStdDev, error.Field, error.ArgumentPosition, error.Reason, error.Expected, error.Found, error.Index, error.ExpectedValue, error.FoundValue) : error;
        }

        int kind = note & 255;
        int position = (note >> 8) - 1;
        if (kind == 2)
        {
            string? text = Marshal.PtrToStringUTF8(Native.NoteText(note));
            return new UncertainResult(double.NaN, double.NaN, grad, [], string.IsNullOrEmpty(text) ? "unavailable" : text);
        }

        List<string> warnings = [];
        if (kind == 1)
        {
            warnings.Add(position >= 0 && position < n ? "near_limit: " + names[position] : "near_limit");
        }

        return new UncertainResult(outValue, outStdDev, grad, warnings, null);
    }
}
