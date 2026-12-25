using System;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.FiniteMath;

/// <summary>An exact fraction with 64-bit parts, lowest terms, positive denominator.</summary>
/// <param name="Num">The numerator.</param>
/// <param name="Den">The denominator.</param>
public readonly record struct Fraction(long Num, long Den)
{
    /// <summary>Gets the value as a double.</summary>
    public double ToDouble() => (double)Num / Den;

    /// <summary>Makes a whole number.</summary>
    /// <param name="n">The integer.</param>
    /// <returns>n/1.</returns>
    public static Fraction Of(long n) => new(n, 1);
}

/// <summary>Whether the problem is maximized or minimized.</summary>
public enum LpSense
{
    /// <summary>Maximize.</summary>
    Maximize = 0,

    /// <summary>Minimize.</summary>
    Minimize = 1,
}

/// <summary>A row relation: -1 for at most, 0 for equal, 1 for at least.</summary>
public enum LpRelation
{
    /// <summary>Row is at most the right side.</summary>
    Le = -1,

    /// <summary>Row equals the right side.</summary>
    Eq = 0,

    /// <summary>Row is at least the right side.</summary>
    Ge = 1,
}

/// <summary>The end state of a solve.</summary>
public enum LpStatus
{
    /// <summary>An optimum was found.</summary>
    Optimal = 0,

    /// <summary>No point fits every row.</summary>
    Infeasible = 1,

    /// <summary>The objective has no bound.</summary>
    Unbounded = 2,
}

/// <summary>Result of a double solve. The arrays are empty unless the status is optimal.</summary>
/// <param name="Status">End state.</param>
/// <param name="X">Variable values.</param>
/// <param name="Objective">Objective value.</param>
/// <param name="Slack">Slack of each row.</param>
/// <param name="Dual">Shadow price of each row.</param>
/// <param name="ReducedCost">Reduced cost of each variable.</param>
public sealed record LpResult(LpStatus Status, double[] X, double Objective, double[] Slack, double[] Dual, double[] ReducedCost);

/// <summary>Result of an exact solve. The arrays are empty unless the status is optimal.</summary>
/// <param name="Status">End state.</param>
/// <param name="X">Variable values.</param>
/// <param name="Objective">Objective value.</param>
/// <param name="Slack">Slack of each row.</param>
/// <param name="Dual">Shadow price of each row.</param>
/// <param name="ReducedCost">Reduced cost of each variable.</param>
public sealed record LpExactResult(LpStatus Status, Fraction[] X, Fraction Objective, Fraction[] Slack, Fraction[] Dual, Fraction[] ReducedCost);

/// <summary>One tableau seen during the steps.</summary>
/// <param name="Phase">1 or 2.</param>
/// <param name="Rows">Constraint rows.</param>
/// <param name="Cols">Columns before the right side.</param>
/// <param name="Cells">(Rows+1)*(Cols+1) cells, row-major; last row is the cost row.</param>
/// <param name="Entering">Entering column, or -1.</param>
/// <param name="Leaving">Leaving row, or -1.</param>
public sealed record LpStep(int Phase, int Rows, int Cols, Fraction[] Cells, long Entering, long Leaving);

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct LpExactOut
{
    public long* XNum;
    public long* XDen;
    public long* ObjNum;
    public long* ObjDen;
    public long* SlackNum;
    public long* SlackDen;
    public long* DualNum;
    public long* DualDen;
    public long* RcNum;
    public long* RcDen;
}

internal static unsafe partial class Native
{
    [LibraryImport(Library, EntryPoint = "rm_finite_lp_solve")]
    internal static partial int LpSolve(int sense, nuint n, nuint m, double* c, double* a, int* relations, double* b, int* status, double* x, double* objective, double* slack, double* dual, double* reducedCost, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_lp_solve_exact")]
    internal static partial int LpSolveExact(int sense, nuint n, nuint m, long* cNum, long* cDen, long* aNum, long* aDen, int* relations, long* bNum, long* bDen, int* status, LpExactOut* output, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_lp_solve_steps")]
    internal static partial int LpSolveSteps(int sense, nuint n, nuint m, long* cNum, long* cDen, long* aNum, long* aDen, int* relations, long* bNum, long* bDen, delegate* unmanaged[Cdecl]<void*, int, nuint, nuint, long*, long*, long, long, int> callback, void* user, int* status, Detail* detail);
}

/// <summary>Exact linear programming by the simplex method (A is one flat row-major array of m rows and n columns).</summary>
public static unsafe partial class Calc
{
    private sealed class LpSink
    {
        public Func<LpStep, bool> Callback = _ => false;
        public Exception? Failure;
    }

    private static void LpShape(string fn, int n, int m, int a, int rel)
    {
        if (n < 1 || n > 64 || m < 1 || m > 64)
        {
            throw new FiniteMathException(fn, ErrorKind.InvalidInput, "n", "n and m must be 1 to 64");
        }

        if (a != n * m)
        {
            throw new FiniteMathException(fn, ErrorKind.LengthMismatch, "a", "wrong array length", expected: (ulong)(n * m), found: (ulong)a);
        }

        if (rel != m)
        {
            throw new FiniteMathException(fn, ErrorKind.LengthMismatch, "relations", "wrong array length", expected: (ulong)m, found: (ulong)rel);
        }
    }

    private static int[] LpCodes(LpRelation[] r)
    {
        var codes = new int[r.Length];
        for (int i = 0; i < r.Length; i++)
        {
            codes[i] = (int)r[i];
        }

        return codes;
    }

    /// <summary>Solves in doubles. Calls rm_finite_lp_solve.</summary>
    /// <param name="sense">Maximize or minimize.</param>
    /// <param name="c">Objective coefficients, n values.</param>
    /// <param name="a">Constraint matrix, m*n values, row-major.</param>
    /// <param name="relations">One relation per row.</param>
    /// <param name="b">Right sides, m values.</param>
    /// <returns>The result.</returns>
    public static LpResult LpSolve(LpSense sense, double[] c, double[] a, LpRelation[] relations, double[] b)
    {
        int n = c.Length;
        int m = b.Length;
        LpShape("LpSolve", n, m, a.Length, relations.Length);
        int[] rel = LpCodes(relations);
        var x = new double[n];
        var rc = new double[n];
        var slack = new double[m];
        var dual = new double[m];
        double objective = 0;
        int status = 0;
        Detail d = default;
        int code;
        fixed (double* pc = c, pa = a, pb = b, px = x, prc = rc, ps = slack, pd = dual)
        fixed (int* pr = rel)
        {
            code = Native.LpSolve((int)sense, (nuint)n, (nuint)m, pc, pa, pr, pb, &status, px, &objective, ps, pd, prc, &d);
        }

        if (code != 0)
        {
            throw FiniteMathException.From("LpSolve", code, &d);
        }

        return status == 0
            ? new LpResult(LpStatus.Optimal, x, objective, slack, dual, rc)
            : new LpResult((LpStatus)status, [], 0, [], [], []);
    }

    private static void LpSplit(Fraction[] f, out long[] num, out long[] den)
    {
        num = new long[f.Length];
        den = new long[f.Length];
        for (int i = 0; i < f.Length; i++)
        {
            num[i] = f[i].Num;
            den[i] = f[i].Den;
        }
    }

    private static Fraction[] LpJoin(long[] num, long[] den)
    {
        var r = new Fraction[num.Length];
        for (int i = 0; i < r.Length; i++)
        {
            r[i] = new Fraction(num[i], den[i]);
        }

        return r;
    }

    /// <summary>Solves in exact fractions. Calls rm_finite_lp_solve_exact.</summary>
    /// <param name="sense">Maximize or minimize.</param>
    /// <param name="c">Objective coefficients, n values.</param>
    /// <param name="a">Constraint matrix, m*n values, row-major.</param>
    /// <param name="relations">One relation per row.</param>
    /// <param name="b">Right sides, m values.</param>
    /// <returns>The result in fractions.</returns>
    public static LpExactResult LpSolveExact(LpSense sense, Fraction[] c, Fraction[] a, LpRelation[] relations, Fraction[] b)
    {
        int n = c.Length;
        int m = b.Length;
        LpShape("LpSolveExact", n, m, a.Length, relations.Length);
        int[] rel = LpCodes(relations);
        LpSplit(c, out long[] cn, out long[] cd);
        LpSplit(a, out long[] an, out long[] ad);
        LpSplit(b, out long[] bn, out long[] bd);
        var xn = new long[n];
        var xd = new long[n];
        var rn = new long[n];
        var rd = new long[n];
        var sn = new long[m];
        var sd = new long[m];
        var dn = new long[m];
        var dd = new long[m];
        long on = 0;
        long od = 1;
        int status = 0;
        Detail d = default;
        int code;
        fixed (long* pcn = cn, pcd = cd, pan = an, pad = ad, pbn = bn, pbd = bd)
        fixed (long* pxn = xn, pxd = xd, prn = rn, prd = rd, psn = sn, psd = sd, pdn = dn, pdd = dd)
        fixed (int* pr = rel)
        {
            var o = new LpExactOut { XNum = pxn, XDen = pxd, ObjNum = &on, ObjDen = &od, SlackNum = psn, SlackDen = psd, DualNum = pdn, DualDen = pdd, RcNum = prn, RcDen = prd };
            code = Native.LpSolveExact((int)sense, (nuint)n, (nuint)m, pcn, pcd, pan, pad, pr, pbn, pbd, &status, &o, &d);
        }

        if (code != 0)
        {
            throw FiniteMathException.From("LpSolveExact", code, &d);
        }

        return status == 0
            ? new LpExactResult(LpStatus.Optimal, LpJoin(xn, xd), new Fraction(on, od), LpJoin(sn, sd), LpJoin(dn, dd), LpJoin(rn, rd))
            : new LpExactResult((LpStatus)status, [], default, [], [], []);
    }

    [UnmanagedCallersOnly(CallConvs = [typeof(CallConvCdecl)])]
    private static int LpTrampoline(void* user, int phase, nuint rows, nuint cols, long* num, long* den, long entering, long leaving)
    {
        var sink = (LpSink)GCHandle.FromIntPtr((IntPtr)user).Target!;
        try
        {
            int count = (int)((rows + 1) * (cols + 1));
            var cells = new Fraction[count];
            for (int i = 0; i < count; i++)
            {
                cells[i] = new Fraction(num[i], den[i]);
            }

            return sink.Callback(new LpStep(phase, (int)rows, (int)cols, cells, entering, leaving)) ? 1 : 0;
        }
        catch (Exception e)
        {
            sink.Failure = e;
            return 1;
        }
    }

    /// <summary>Solves and calls the callback for each tableau. Calls rm_finite_lp_solve_steps.</summary>
    /// <param name="sense">Maximize or minimize.</param>
    /// <param name="c">Objective coefficients, n values.</param>
    /// <param name="a">Constraint matrix, m*n values, row-major.</param>
    /// <param name="relations">One relation per row.</param>
    /// <param name="b">Right sides, m values.</param>
    /// <param name="callback">Gets each tableau; return true to stop (the call then throws). An exception stops the solve and is thrown again here, never across the C call.</param>
    /// <returns>The end state.</returns>
    public static LpStatus LpSolveSteps(LpSense sense, Fraction[] c, Fraction[] a, LpRelation[] relations, Fraction[] b, Func<LpStep, bool> callback)
    {
        int n = c.Length;
        int m = b.Length;
        LpShape("LpSolveSteps", n, m, a.Length, relations.Length);
        int[] rel = LpCodes(relations);
        LpSplit(c, out long[] cn, out long[] cd);
        LpSplit(a, out long[] an, out long[] ad);
        LpSplit(b, out long[] bn, out long[] bd);
        var sink = new LpSink { Callback = callback };
        GCHandle h = GCHandle.Alloc(sink);
        int status = 0;
        Detail d = default;
        int code;
        try
        {
            fixed (long* pcn = cn, pcd = cd, pan = an, pad = ad, pbn = bn, pbd = bd)
            fixed (int* pr = rel)
            {
                code = Native.LpSolveSteps((int)sense, (nuint)n, (nuint)m, pcn, pcd, pan, pad, pr, pbn, pbd, &LpTrampoline, (void*)GCHandle.ToIntPtr(h), &status, &d);
            }
        }
        finally
        {
            h.Free();
        }

        if (sink.Failure != null)
        {
            System.Runtime.ExceptionServices.ExceptionDispatchInfo.Capture(sink.Failure).Throw();
        }

        if (code != 0)
        {
            throw FiniteMathException.From("LpSolveSteps", code, &d);
        }

        return (LpStatus)status;
    }
}
