using System.Reflection;
using System.Runtime.InteropServices;

namespace RiceMath.FluidFittings;

internal static partial class Native
{
    private const string LibraryName = "ricemath_fluid_fittings_capi";
    private const string Variable = "RICEMATH_FLUID_FITTINGS_LIB";

    static Native()
    {
        NativeLibrary.SetDllImportResolver(typeof(Native).Assembly, Resolve);
    }

    internal static string FileName =>
        OperatingSystem.IsWindows() ? LibraryName + ".dll"
        : OperatingSystem.IsMacOS() ? "lib" + LibraryName + ".dylib"
        : "lib" + LibraryName + ".so";

    private static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != LibraryName)
        {
            return IntPtr.Zero;
        }

        string? file = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(file))
        {
            if (NativeLibrary.TryLoad(file, out IntPtr handle))
            {
                return handle;
            }

            throw new DllNotFoundException($"The file named by {Variable} ('{file}') cannot be loaded. The expected file name is {FileName}.");
        }

        string rid = RuntimeInformation.RuntimeIdentifier;
        string packaged = Path.Combine(AppContext.BaseDirectory, "runtimes", rid, "native", FileName);
        if (File.Exists(packaged) && NativeLibrary.TryLoad(packaged, out IntPtr packagedHandle))
        {
            return packagedHandle;
        }

        if (NativeLibrary.TryLoad(LibraryName, assembly, path, out IntPtr systemHandle))
        {
            return systemHandle;
        }

        throw new DllNotFoundException($"The C library is not found. Set the environment variable {Variable} to the full path of {FileName}, or put {FileName} where the system searches for libraries.");
    }
}
