using System.Runtime.InteropServices;

namespace RiceMath.FluidFittings;

public static partial class FluidFittings
{
    /// <summary>Gets the version of the core library as text.</summary>
    public static string Version => Marshal.PtrToStringUTF8(Native.Version()) ?? string.Empty;
}
