using System;
using System.IO;
using System.Reflection;
using System.Runtime.InteropServices;

namespace RiceMath.FiniteMath;

internal static class Loader
{
    internal const string Variable = "RICEMATH_FINITE_MATH_LIB";

    private static bool installed;

    internal static string FileName
    {
        get
        {
            if (OperatingSystem.IsWindows())
            {
                return Native.Library + ".dll";
            }

            return OperatingSystem.IsMacOS() ? "lib" + Native.Library + ".dylib" : "lib" + Native.Library + ".so";
        }
    }

    internal static void Install()
    {
        if (installed)
        {
            return;
        }

        installed = true;
        NativeLibrary.SetDllImportResolver(typeof(Loader).Assembly, Resolve);
    }

    private static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != Native.Library)
        {
            return IntPtr.Zero;
        }

        string? named = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(named))
        {
            if (NativeLibrary.TryLoad(named, out IntPtr handle))
            {
                return handle;
            }

            throw new DllNotFoundException("The file named by the environment variable " + Variable + " (" + named + ") cannot be loaded. The expected file name is " + FileName + ".");
        }

        string arch = RuntimeInformation.ProcessArchitecture == Architecture.Arm64 ? "arm64" : "x64";
        string family = OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux";
        string[] folders =
        [
            Path.Combine(AppContext.BaseDirectory, "runtimes", family + "-" + arch, "native"),
            Path.Combine(AppContext.BaseDirectory, "runtimes", RuntimeInformation.RuntimeIdentifier, "native"),
            Path.Combine(AppContext.BaseDirectory, "runtimes", family, "native"),
            AppContext.BaseDirectory,
        ];
        foreach (string folder in folders)
        {
            string file = Path.Combine(folder, FileName);
            if (File.Exists(file) && NativeLibrary.TryLoad(file, out IntPtr packaged))
            {
                return packaged;
            }
        }

        if (NativeLibrary.TryLoad(Native.Library, assembly, path, out IntPtr system))
        {
            return system;
        }

        throw new DllNotFoundException("The C library was not found. Set the environment variable " + Variable + " to the path of the file " + FileName + ", or put that file next to your program or in the system library path.");
    }
}
