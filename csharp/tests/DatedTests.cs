using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using RiceMath.FiniteMath;

namespace RiceMath.FiniteMath.Tests;

/// <summary>Replays the xnpv and xirr rows of tests/fixtures/dated.tsv with the tolerance of tests/dated.rs.</summary>
internal static class DatedTests
{
    public static void Run(List<string> fail, string root)
    {
        double worstX = 0;
        double worstI = 0;
        int nx = 0;
        int ni = 0;
        foreach (string line in File.ReadAllLines(Path.Combine(root, "tests", "fixtures", "dated.tsv")))
        {
            string[] f = line.Split('\t');
            if (line.StartsWith('#') || (f[0] != "xnpv" && f[0] != "xirr"))
            {
                continue;
            }

            double[] v = new double[f.Length - 1];
            for (int i = 1; i < f.Length; i++)
            {
                v[i - 1] = double.Parse(f[i], CultureInfo.InvariantCulture);
            }

            if (f[0] == "xnpv")
            {
                int k = (int)v[1];
                double[] a = v[2..(2 + k)];
                long[] d = new long[k];
                for (int i = 0; i < k; i++)
                {
                    d[i] = (long)v[2 + k + i];
                }

                double y = Calc.Xnpv(v[0], a, d);
                DateOnly[] dates = Array.ConvertAll(d, x => DateOnly.FromDayNumber((int)x));
                DateTime[] times = Array.ConvertAll(dates, x => x.ToDateTime(new TimeOnly(13, 30)));
                if (Calc.Xnpv(v[0], a, dates) != y || Calc.Xnpv(v[0], a, times) != y)
                {
                    fail.Add("Xnpv date forms differ from the day numbers");
                }

                double[] years = Array.ConvertAll(d, x => x / 365.0);
                double z = Calc.NpvDated(v[0], a, years);
                double want = v[2 + 2 * k];
                double scale = v[2 + 2 * k + 1];
                worstX = Math.Max(worstX, Math.Abs(y - want) / (scale * 2.220446049250313e-16));
                worstX = Math.Max(worstX, Math.Abs(z - want) / (scale * 2.220446049250313e-16));
                nx++;
            }
            else
            {
                int k = (int)v[0];
                double[] a = v[1..(1 + k)];
                long[] d = new long[k];
                for (int i = 0; i < k; i++)
                {
                    d[i] = (long)v[1 + k + i];
                }

                double[] o = v[(1 + 2 * k)..];
                double r = Calc.Xirr(a, d, 0.1);
                double x = 1 + o[0];
                double allowed = Math.Max(2.220446049250313e-16 * o[1] / Math.Abs(o[2]) * x, 2.220446049250313e-16 * x);
                worstI = Math.Max(worstI, Math.Abs(r - o[0]) / allowed);
                ni++;
            }
        }

        if (nx < 21 || ni < 18 || worstX > 64 || worstI > 64)
        {
            fail.Add("dated replay: xnpv " + nx + " rows worst " + worstX + ", xirr " + ni + " rows worst " + worstI);
        }

        Behaviour(fail);
        double[] amounts = [-10000, 2750, 4250, 3250, 2750];
        long[] days = [0, 60, 303, 411, 456];
        string readme = File.ReadAllText(Path.Combine(root, "csharp", "README.md"));
        foreach (string line in new[]
        {
            "dated xnpv " + Calc.Xnpv(0.09, amounts, days).ToString("F6", CultureInfo.InvariantCulture),
            "dated xirr " + Calc.Xirr(amounts, days, 0.1).ToString("F6", CultureInfo.InvariantCulture),
        })
        {
            if (!readme.Contains(line, StringComparison.Ordinal))
            {
                fail.Add("csharp/README.md does not show: " + line);
            }
        }
    }

    private static void Behaviour(List<string> fail)
    {
        double[] a = [-100.0, 110.0];
        try
        {
            _ = Calc.Xnpv(0.1, a, new long[] { 10, 5 });
            fail.Add("Xnpv with a day before the first day did not throw");
        }
        catch (FiniteMathException e)
        {
            if (e.Kind != ErrorKind.InvalidInput || e.Field != "day_numbers")
            {
                fail.Add("Xnpv error is " + e.Kind + " " + e.Field);
            }
        }

        double[] roots = Calc.XirrAll(a, new long[] { 0, 365 }, -0.5, 5.0);
        if (roots.Length != 1 || Math.Abs(roots[0] - 0.1) > 1e-9)
        {
            fail.Add("XirrAll gave " + roots.Length + " roots");
        }

        (double v, double s) = Calc.XirrU(a, [1.0, 1.0], new long[] { 0, 365 }, 0.1);
        if (Math.Abs(v - 0.1) > 1e-9 || !(s > 0))
        {
            fail.Add("XirrU gave " + v + " " + s);
        }

        float f = Calc.Xnpv(0.1f, [-100f, 110f], new long[] { 0, 365 });
        if (Math.Abs(f) > 1e-3)
        {
            fail.Add("Xnpv f32 gave " + f);
        }
    }
}
