using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;
using System.Text;

namespace RiceMath.FluidFittings;

[InlineArray(32)]
internal struct FieldText
{
    private byte element;
}

[InlineArray(128)]
internal struct ReasonText
{
    private byte element;
}

[StructLayout(LayoutKind.Sequential)]
internal struct ErrorDetail
{
    public int Code;
    public uint Set;
    public ulong Expected;
    public ulong Found;
    public ulong Index;
    public double ExpectedValue;
    public double FoundValue;
    public FieldText Field;
    public ReasonText Reason;
}

/// <summary>The C library rejected a call. The parts are those of the C error detail.</summary>
public sealed class FluidFittingsException : Exception
{
    internal FluidFittingsException(ErrorKind kind, string field, int argumentPosition, string reason, ulong? expected, ulong? found, ulong? index, double? expectedValue, double? foundValue)
        : base(Describe(kind, field, reason))
    {
        Kind = kind;
        Field = field;
        ArgumentPosition = argumentPosition;
        Reason = reason;
        Expected = expected;
        Found = found;
        Index = index;
        ExpectedValue = expectedValue;
        FoundValue = foundValue;
    }

    /// <summary>The kind of the error.</summary>
    public ErrorKind Kind { get; }

    /// <summary>The name of the argument that is wrong, or an empty text.</summary>
    public string Field { get; }

    /// <summary>The place of that argument, counted from 0, or -1 when there is none.</summary>
    public int ArgumentPosition { get; }

    /// <summary>The reason in words, or an empty text.</summary>
    public string Reason { get; }

    /// <summary>An expected count or size, when the library gives one.</summary>
    public ulong? Expected { get; }

    /// <summary>A found count or size, when the library gives one.</summary>
    public ulong? Found { get; }

    /// <summary>A position, when the library gives one.</summary>
    public ulong? Index { get; }

    /// <summary>An expected value, when the library gives one.</summary>
    public double? ExpectedValue { get; }

    /// <summary>A found value, when the library gives one.</summary>
    public double? FoundValue { get; }

    internal static FluidFittingsException From(int status, in ErrorDetail detail)
    {
        int rawKind = status & 255;
        ErrorKind kind = rawKind is >= 1 and <= 5 ? (ErrorKind)rawKind : ErrorKind.UnknownError;
        int position = (status >> 8) - 1;
        uint set = detail.Set;
        return new FluidFittingsException(
            kind,
            Text(detail.Field),
            position,
            Text(detail.Reason),
            (set & 1) != 0 ? detail.Expected : null,
            (set & 2) != 0 ? detail.Found : null,
            (set & 4) != 0 ? detail.Index : null,
            (set & 8) != 0 ? detail.ExpectedValue : null,
            (set & 16) != 0 ? detail.FoundValue : null);
    }

    private static string Describe(ErrorKind kind, string field, string reason)
    {
        string head = field.Length == 0 ? kind.ToString() : kind + ": " + field;
        return reason.Length == 0 ? head : head + ": " + reason;
    }

    private static string Text(ReadOnlySpan<byte> bytes)
    {
        int end = bytes.IndexOf((byte)0);
        return Encoding.UTF8.GetString(end < 0 ? bytes : bytes[..end]);
    }
}
