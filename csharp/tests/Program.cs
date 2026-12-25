using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Text.RegularExpressions;
using System.Threading;
using RiceMath.FiniteMath;

namespace RiceMath.FiniteMath.Tests;

/// <summary>A console program that runs the tests and returns a non-zero exit code on a failure.</summary>
public static class Program
{
    private static readonly List<string> Failures = [];

    /// <summary>Runs the tests.</summary>
    /// <param name="args">With --loader-child, tries one call and prints the loader message.</param>
    /// <returns>0 when every test passes.</returns>
    public static int Main(string[] args)
    {
        if (args.Length > 0 && args[0] == "--loader-child")
        {
            return LoaderChild();
        }

        string? root = Replay.FindRoot();
        string built = root == null ? string.Empty : Path.Combine(root, "target", "release", "libricemath_finite_math_capi.so");
        if (string.IsNullOrEmpty(Environment.GetEnvironmentVariable("RICEMATH_FINITE_MATH_LIB")) && File.Exists(built))
        {
            Environment.SetEnvironmentVariable("RICEMATH_FINITE_MATH_LIB", built);
        }

        Run("coverage", Coverage);
        Run("replay", ReplayAll);
        Run("bonds", () => BondTests.Run(root!, Failures));
        Run("errors", Errors);
        Run("threads", Threads);
        Run("loader", Loader);
        Run("example", ExampleMatchesReadme);
        Run("uncertain", UncertainAll);
        Run("dated", DatedAll);
        Run("linear programming", () => LpTests.Run(m => Failures.Add(m), root ?? throw new InvalidOperationException("repository root not found")));
        if (Failures.Count > 0)
        {
            foreach (string failure in Failures.Take(30))
            {
                Console.WriteLine(failure);
            }

            Console.WriteLine(Failures.Count + " failures");
            return 1;
        }

        Console.WriteLine("all tests ok");
        return 0;
    }

    private static void Run(string name, Action test)
    {
        int before = Failures.Count;
        try
        {
            test();
        }
        catch (Exception e)
        {
            Failures.Add(name + ": " + e);
        }

        Console.WriteLine(name + (Failures.Count == before ? ": ok" : ": FAILED"));
    }

    private static void Expect(bool ok, string message)
    {
        if (!ok)
        {
            lock (Failures)
            {
                Failures.Add(message);
            }
        }
    }

    private static string Read(string relative)
    {
        string root = Replay.FindRoot() ?? throw new InvalidOperationException("repository root not found");
        return File.ReadAllText(Path.Combine(root, relative));
    }

    private static string Pascal(string snake) => string.Concat(snake.Split('_').Select(w => char.ToUpperInvariant(w[0]) + w.Substring(1)));

    // Every function of the C header has a method of Calc or a named reason in csharp/README.md.
    private static void Coverage()
    {
        string header = Read("capi/include/ricemath_finite_math.h");
        string readme = Read("csharp/README.md");
        var names = Regex.Matches(header, @"\brm_finite_(\w+)\(").Select(m => m.Groups[1].Value).Distinct().ToList();
        Expect(names.Count > 80, "the header lists only " + names.Count + " functions");
        foreach (string name in names)
        {
            string method = Pascal(name.EndsWith("_f32", StringComparison.Ordinal) ? name[..^4] : name);
            bool has = typeof(Calc).GetMember(method).Length > 0;
            bool listed = Regex.IsMatch(readme, "^- `rm_finite_" + name + "`: .+", RegexOptions.Multiline);
            Expect(has || listed, "rm_finite_" + name + " has no method " + method + " and no reason in csharp/README.md");
            if (name.EndsWith("_f32", StringComparison.Ordinal))
            {
                int count = typeof(Calc).GetMethods().Count(m => m.Name == method);
                Expect(count >= 2 || listed, method + " has no float overload");
            }
        }
    }

    private static void ReplayAll()
    {
        var seen = new HashSet<string>();
        int a = Replay.Run("finite.tsv", false, Failures, seen);
        int b = Replay.Run("finite_f32.tsv", true, Failures, seen);
        Console.WriteLine("  rows replayed: " + a + " and " + b);
        Expect(seen.Count >= 80, "only " + seen.Count + " function forms were replayed");
    }

    private static void Errors()
    {
        var e = Assert<FiniteMathException>(() => Calc.Pmt(-1.0, 360, 200000.0, 0.0, When.End));
        Expect(e.Kind == ErrorKind.InvalidInput && e.Field == "rate" && e.Reason.Length > 0 && e.Position >= 0, "pmt error: " + e.Message);
        var s = Assert<FiniteMathException>(() => Calc.Inverse(2, [1.0, 2.0, 2.0, 4.0]));
        Expect(s.Kind == ErrorKind.Singular, "singular matrix gave " + s.Kind);
        var l = Assert<FiniteMathException>(() => Calc.Determinant(2, [1.0, 2.0, 3.0]));
        Expect(l.Kind == ErrorKind.LengthMismatch && l.Expected == 4 && l.Found == 3, "length error: " + l.Message);
        var n = Assert<FiniteMathException>(() => Calc.Add(-1, 2, ReadOnlySpan<double>.Empty, ReadOnlySpan<double>.Empty));
        Expect(n.Kind == ErrorKind.InvalidInput, "negative size gave " + n.Kind);
        var z = Assert<FiniteMathException>(() => Calc.Npv(0.1, ReadOnlySpan<double>.Empty));
        Expect(z.Kind != ErrorKind.NullPointer, "an empty slice gave a null pointer error");
        Expect(Math.Abs(Calc.Pmt(0.005, 360, 200000.0, 0.0, When.End) + 1199.101050) < 1e-5, "the process goes on after an error");
        Expect(Calc.Version.Length > 0, "version is empty");
    }

    private static T Assert<T>(Action action)
        where T : Exception
    {
        try
        {
            action();
        }
        catch (T e)
        {
            return e;
        }

        throw new InvalidOperationException("no exception of type " + typeof(T).Name);
    }

    // 4 threads call methods at the same time, and each result agrees with the single thread result.
    private static void Threads()
    {
        double pay = Calc.Pmt(0.005, 360, 200000.0, 0.0, When.End);
        Period[] table = Calc.Schedule(0.005, 360, 200000.0);
        double[] solved = Calc.Solve(2, [2.0, 1.0, 1.0, 3.0], [3.0, 5.0]);
        var threads = new List<Thread>();
        for (int t = 0; t < 4; t++)
        {
            var thread = new Thread(() =>
            {
                for (int i = 0; i < 300; i++)
                {
                    Expect(Calc.Pmt(0.005, 360, 200000.0, 0.0, When.End) == pay, "pmt differs on a thread");
                    Expect(Calc.Schedule(0.005, 360, 200000.0).SequenceEqual(table), "schedule differs on a thread");
                    Expect(Calc.Solve(2, [2.0, 1.0, 1.0, 3.0], [3.0, 5.0]).SequenceEqual(solved), "solve differs on a thread");
                    try
                    {
                        Calc.Pmt(-1.0, 360, 1.0, 0.0, When.End);
                        Expect(false, "no error on a thread");
                    }
                    catch (FiniteMathException e)
                    {
                        Expect(e.Kind == ErrorKind.InvalidInput, "wrong error kind on a thread");
                    }
                }
            });
            threads.Add(thread);
            thread.Start();
        }

        threads.ForEach(t => t.Join());
    }

    private static int LoaderChild()
    {
        try
        {
            Console.WriteLine(Calc.Version);
            return 0;
        }
        catch (DllNotFoundException e)
        {
            Console.WriteLine(e.Message);
            return 3;
        }
    }

    // A child process with a wrong file in the variable gets a message with the variable and the file name.
    private static void Loader()
    {
        string dll = typeof(Program).Assembly.Location;
        var info = new ProcessStartInfo(Environment.ProcessPath ?? "dotnet") { RedirectStandardOutput = true };
        if (!(Environment.ProcessPath ?? string.Empty).EndsWith(Path.GetFileName(dll), StringComparison.Ordinal))
        {
            info.ArgumentList.Add(dll);
        }

        info.ArgumentList.Add("--loader-child");
        info.Environment["RICEMATH_FINITE_MATH_LIB"] = Path.Combine(Path.GetTempPath(), "no-such-dir", "libricemath_finite_math_capi.so");
        using Process p = Process.Start(info)!;
        string output = p.StandardOutput.ReadToEnd();
        p.WaitForExit();
        Expect(p.ExitCode == 3, "the child did not report a load error: " + output);
        Expect(output.Contains("RICEMATH_FINITE_MATH_LIB", StringComparison.Ordinal) && output.Contains("ricemath_finite_math_capi", StringComparison.Ordinal), "the loader message is " + output);
    }

    private static void DatedAll()
    {
        List<string> fail = [];
        DatedTests.Run(fail, Replay.FindRoot() ?? throw new InvalidOperationException("repository root not found"));
        foreach (string f in fail)
        {
            Expect(false, f);
        }
    }

    private static void UncertainAll()
    {
        List<string> fail = [];
        UncertainTests.PlainCalls(fail);
        UncertainTests.ReferenceReplay(fail, Replay.FindRoot() ?? throw new InvalidOperationException("repository root not found"));
        UncertainTests.Behaviour(fail);
        var writer = new StringWriter(CultureInfo.InvariantCulture);
        UncertainTests.Example(writer);
        string readme = Read("csharp/README.md");
        foreach (string line in writer.ToString().Split('\n', StringSplitOptions.RemoveEmptyEntries))
        {
            Expect(readme.Contains(line.TrimEnd('\r'), StringComparison.Ordinal), "csharp/README.md does not show the output line: " + line);
        }

        foreach (string f in fail)
        {
            Expect(false, f);
        }
    }

    private static void ExampleMatchesReadme()
    {
        string readme = Read("csharp/README.md");
        var writer = new StringWriter(CultureInfo.InvariantCulture);
        Example.Run(writer);
        foreach (string line in writer.ToString().Split('\n', StringSplitOptions.RemoveEmptyEntries))
        {
            Expect(readme.Contains(line.TrimEnd('\r'), StringComparison.Ordinal), "csharp/README.md does not show the output line: " + line);
        }
    }
}
