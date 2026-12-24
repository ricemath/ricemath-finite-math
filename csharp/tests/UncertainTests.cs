using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using RiceMath.FiniteMath;

namespace RiceMath.FiniteMath.Tests;

/// <summary>Tests of the Measured overloads: plain calls, the reference table, warnings and errors.</summary>
internal static class UncertainTests
{
    private static double[] Floats(string text)
    {
        string[] parts = text.Split(',');
        double[] result = new double[parts.Length];
        for (int i = 0; i < parts.Length; i++)
        {
            result[i] = double.Parse(parts[i], CultureInfo.InvariantCulture);
        }

        return result;
    }

    private static uint Extra(string extra, string key)
    {
        foreach (string part in extra.Split(','))
        {
            if (part.StartsWith(key + "=", StringComparison.Ordinal))
            {
                return uint.Parse(part.Substring(key.Length + 1), CultureInfo.InvariantCulture);
            }
        }

        return 0;
    }

    private static bool Close(double got, double want) => Math.Abs(got - want) <= (1e-9 * Math.Abs(want)) + 1e-12;

    /// <summary>Plain calls with double and float arguments compile without a cast and keep their bits.</summary>
    /// <param name="fail">The list that receives a failure text.</param>
    internal static void PlainCalls(List<string> fail)
    {
        // These calls prove that no overload became ambiguous.
        double d = Calc.Fv(0.05, 10.0, -100.0, 500.0);
        double db = Calc.Fv(0.05, 10.0, -100.0, 500.0, When.Begin);
        float f = Calc.Fv(0.05f, 10.0f, -100.0f, 500.0f);
        double ci = Calc.CompoundAmount(1000.0, 0.05, 12, 2.0);
        float cf = Calc.CompoundAmount(1000.0f, 0.05f, 12, 2.0f);
        double sl = Calc.StraightLine(1000.0, 100.0, 5);
        if (BitConverter.DoubleToInt64Bits(Calc.Fv(new Measured(0.05, 0.0), Measured.Exact(10.0), Measured.Exact(-100.0), Measured.Exact(500.0)).Value) != BitConverter.DoubleToInt64Bits(d))
        {
            fail.Add("uncertain Fv value has other bits than the plain call");
        }

        if (BitConverter.DoubleToInt64Bits(Calc.Fv(Measured.Exact(0.05), Measured.Exact(10.0), Measured.Exact(-100.0), Measured.Exact(500.0), When.Begin).Value) != BitConverter.DoubleToInt64Bits(db))
        {
            fail.Add("uncertain Fv (begin) value has other bits than the plain call");
        }

        if (BitConverter.DoubleToInt64Bits(Calc.CompoundAmount(Measured.Exact(1000.0), Measured.Exact(0.05), 12, Measured.Exact(2.0)).Value) != BitConverter.DoubleToInt64Bits(ci))
        {
            fail.Add("uncertain CompoundAmount value has other bits than the plain call");
        }

        if (BitConverter.DoubleToInt64Bits(Calc.StraightLine(Measured.Exact(1000.0), Measured.Exact(100.0), 5).Value) != BitConverter.DoubleToInt64Bits(sl))
        {
            fail.Add("uncertain StraightLine value has other bits than the plain call");
        }

        if (float.IsNaN(f) || float.IsNaN(cf))
        {
            fail.Add("a float call gave NaN");
        }
    }

    /// <summary>Replays tests/data/uncertain_reference.tsv through the overload and the Propagate method.</summary>
    /// <param name="fail">The list that receives a failure text.</param>
    /// <param name="root">The repository root.</param>
    internal static void ReferenceReplay(List<string> fail, string root)
    {
        int rows = 0;
        foreach (string line in File.ReadAllLines(Path.Combine(root, "tests", "data", "uncertain_reference.tsv")))
        {
            if (line.Length == 0 || line[0] == '#')
            {
                continue;
            }

            string[] c = line.Split('\t');
            string fn = c[0];
            double[] x = Floats(c[2]);
            double[] sd = Floats(c[3]);
            double[] wantGrad = Floats(c[4]);
            double wantSd = Floats(c[5])[0];
            uint per = Extra(c[1], "per");
            uint m = Extra(c[1], "m");
            uint life = Extra(c[1], "life");
            uint period = Extra(c[1], "period");
            When w = Extra(c[1], "when") == 1 ? When.Begin : When.End;
            Measured[] a = new Measured[x.Length];
            for (int i = 0; i < x.Length; i++)
            {
                a[i] = new Measured(x[i], sd[i]);
            }

            MeasuredResult? viaOverload;
            MeasuredResult viaSpans;
            switch (fn)
            {
                case "simple_interest":
                    viaOverload = Calc.SimpleInterest(a[0], a[1], a[2]);
                    viaSpans = Calc.SimpleInterestPropagate(x, sd, default);
                    break;
                case "compound_amount":
                    viaOverload = Calc.CompoundAmount(a[0], a[1], m, a[2]);
                    viaSpans = Calc.CompoundAmountPropagate(x, sd, default, m);
                    break;
                case "continuous_amount":
                    viaOverload = Calc.ContinuousAmount(a[0], a[1], a[2]);
                    viaSpans = Calc.ContinuousAmountPropagate(x, sd, default);
                    break;
                case "effective_rate":
                    viaOverload = Calc.EffectiveRate(a[0], m);
                    viaSpans = Calc.EffectiveRatePropagate(x, sd, default, m);
                    break;
                case "nominal_rate":
                    viaOverload = Calc.NominalRate(a[0], m);
                    viaSpans = Calc.NominalRatePropagate(x, sd, default, m);
                    break;
                case "time_to_multiple":
                    viaOverload = Calc.TimeToMultiple(a[0], a[1]);
                    viaSpans = Calc.TimeToMultiplePropagate(x, sd, default);
                    break;
                case "fv":
                    viaOverload = Calc.Fv(a[0], a[1], a[2], a[3], w);
                    viaSpans = Calc.FvPropagate(x, sd, default, w);
                    break;
                case "pv":
                    viaOverload = Calc.Pv(a[0], a[1], a[2], a[3], w);
                    viaSpans = Calc.PvPropagate(x, sd, default, w);
                    break;
                case "pmt":
                    viaOverload = Calc.Pmt(a[0], a[1], a[2], a[3], w);
                    viaSpans = Calc.PmtPropagate(x, sd, default, w);
                    break;
                case "nper":
                    viaOverload = Calc.Nper(a[0], a[1], a[2], a[3], w);
                    viaSpans = Calc.NperPropagate(x, sd, default, w);
                    break;
                case "rate":
                    viaOverload = Calc.Rate(a[0], a[1], a[2], a[3], w);
                    viaSpans = Calc.RatePropagate(x, sd, default, w);
                    break;
                case "ipmt":
                    viaOverload = Calc.Ipmt(a[0], per, a[1], a[2], a[3], w);
                    viaSpans = Calc.IpmtPropagate(x, sd, default, per, w);
                    break;
                case "ppmt":
                    viaOverload = Calc.Ppmt(a[0], per, a[1], a[2], a[3], w);
                    viaSpans = Calc.PpmtPropagate(x, sd, default, per, w);
                    break;
                case "sum_of_years_digits":
                    viaOverload = Calc.SumOfYearsDigits(a[0], a[1], life, period);
                    viaSpans = Calc.SumOfYearsDigitsPropagate(x, sd, default, life, period);
                    break;
                default:
                    fail.Add("reference table: no case for " + fn);
                    continue;
            }

            rows++;
            foreach (MeasuredResult r in new[] { viaOverload, viaSpans })
            {
                if (!Close(r.StdDev, wantSd))
                {
                    fail.Add(fn + " " + c[1] + ": StdDev " + r.StdDev.ToString("R", CultureInfo.InvariantCulture) + " is not " + wantSd.ToString("R", CultureInfo.InvariantCulture));
                }

                for (int i = 0; i < wantGrad.Length; i++)
                {
                    if (!Close(r.Gradient[i], wantGrad[i]))
                    {
                        fail.Add(fn + " " + c[1] + ": gradient " + i + " is " + r.Gradient[i].ToString("R", CultureInfo.InvariantCulture) + " not " + wantGrad[i].ToString("R", CultureInfo.InvariantCulture));
                    }
                }
            }
        }

        if (rows < 50)
        {
            fail.Add("reference table: only " + rows + " rows replayed");
        }
    }

    /// <summary>Warnings, errors, a correlation matrix and the exact input.</summary>
    /// <param name="fail">The list that receives a failure text.</param>
    internal static void Behaviour(List<string> fail)
    {
        MeasuredResult near = Calc.Fv(new Measured(0.05, 0.6), Measured.Exact(10.0), Measured.Exact(-100.0), Measured.Exact(500.0));
        if (near.Warnings.Count != 1 || near.Warnings[0] != "near_limit: rate" || !near.ToString().Contains("near_limit: rate", StringComparison.Ordinal))
        {
            fail.Add("near_limit warning not as expected: " + near);
        }

        MeasuredResult exact = Calc.Fv(Measured.Exact(0.05), Measured.Exact(10.0), Measured.Exact(-100.0), Measured.Exact(500.0));
        if (exact.StdDev != 0.0 || exact.Warnings.Count != 0 || !exact.IsAvailable)
        {
            fail.Add("exact inputs must give std_dev 0 and no warning");
        }

        foreach (double bad in new[] { -1.0, double.NaN, double.PositiveInfinity })
        {
            try
            {
                Calc.Fv(new Measured(0.05, bad), Measured.Exact(10.0), Measured.Exact(-100.0), Measured.Exact(500.0));
                fail.Add("std_dev " + bad + " did not throw");
            }
            catch (FiniteMathException e)
            {
                if (e.Kind != ErrorKind.InvalidStdDev || e.Field != "std_dev")
                {
                    fail.Add("std_dev error has kind " + e.Kind + " field " + e.Field);
                }
            }
        }

        try
        {
            Calc.Fv(Measured.Exact(-2.0), Measured.Exact(10.0), Measured.Exact(-100.0), Measured.Exact(500.0));
            fail.Add("a nominal value outside the range did not throw");
        }
        catch (FiniteMathException e)
        {
            if (e.Kind != ErrorKind.InvalidInput)
            {
                fail.Add("range error has kind " + e.Kind);
            }
        }

        try
        {
            Calc.FvPropagate(new double[] { 0.05 }, new double[] { 0.0 }, default);
            fail.Add("a wrong span length did not throw");
        }
        catch (FiniteMathException e)
        {
            if (e.Kind != ErrorKind.LengthMismatch)
            {
                fail.Add("length error has kind " + e.Kind);
            }
        }

        double[] x = [1000.0, 0.05, 2.0];
        double[] s = [10.0, 0.01, 0.1];
        MeasuredResult free = Calc.SimpleInterestPropagate(x, s, default);
        MeasuredResult linked = Calc.SimpleInterestPropagate(x, s, [1.0, 0.5, 0.0, 0.5, 1.0, 0.0, 0.0, 0.0, 1.0]);
        if (Close(free.StdDev, linked.StdDev))
        {
            fail.Add("a correlation matrix did not change the std_dev");
        }
    }

    /// <summary>The example of csharp/README.md, uncertain part.</summary>
    /// <param name="output">The writer that receives the lines.</param>
    internal static void Example(TextWriter output)
    {
        // The same loan as the plain example, with a rate known to +/- 0.0005 a month.
        MeasuredResult payment = Calc.Pmt(new Measured(0.06 / 12, 0.0005), Measured.Exact(360.0), Measured.Exact(200000.0), Measured.Exact(0.0));
        output.WriteLine("Monthly payment: " + payment.Value.ToString("F2", CultureInfo.InvariantCulture) + " +/- " + payment.StdDev.ToString("F2", CultureInfo.InvariantCulture));

        // A rate whose range of 2 standard deviations leaves the allowed range gives a warning.
        MeasuredResult wide = Calc.Pmt(new Measured(0.06 / 12, 0.6), Measured.Exact(360.0), Measured.Exact(200000.0), Measured.Exact(0.0));
        output.WriteLine("Warnings: " + string.Join(", ", wide.Warnings));
    }
}
