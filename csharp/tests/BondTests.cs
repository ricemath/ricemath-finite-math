using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using RiceMath.FiniteMath;

namespace RiceMath.FiniteMath.Tests;

/// <summary>Replays the bond and day count reference files and tests invalid input.</summary>
internal static class BondTests
{
    private const double Eps = 2.220446049250313e-16;

    private static double N(string s) => double.Parse(s, CultureInfo.InvariantCulture);

    private static double Rel(double y, double o) => Math.Abs(y - o) / Math.Max(Math.Abs(o), 1e-300);

    private static List<string[]> Rows(string root, string file, string kind) =>
        File.ReadLines(Path.Combine(root, "tests", "fixtures", file))
            .Where(l => l.StartsWith(kind + "\t", StringComparison.Ordinal))
            .Select(l => l.Split('\t').Skip(1).ToArray())
            .ToList();

    private static Date D(string[] r, int i) => new(int.Parse(r[i], CultureInfo.InvariantCulture), uint.Parse(r[i + 1], CultureInfo.InvariantCulture), uint.Parse(r[i + 2], CultureInfo.InvariantCulture));

    private static (long, long) Fraction(string text)
    {
        string[] p = text.Split('/');
        return (long.Parse(p[0], CultureInfo.InvariantCulture), p.Length > 1 ? long.Parse(p[1], CultureInfo.InvariantCulture) : 1);
    }

    internal static void Run(string root, List<string> failures)
    {
        void Expect(bool ok, string what)
        {
            if (!ok)
            {
                failures.Add("bonds: " + what);
            }
        }

        var prices = Rows(root, "bonds.tsv", "price");
        Expect(prices.Count > 150, "price rows");
        foreach (string[] r in prices)
        {
            var b = new Bond(N(r[0]), N(r[1]), uint.Parse(r[2], CultureInfo.InvariantCulture), uint.Parse(r[3], CultureInfo.InvariantCulture), N(r[4]), N(r[5]));
            BondPriceResult p = Calc.BondPrice(b, N(r[6]));
            Expect(Rel(p.Dirty, N(r[7])) <= 16 * Eps && Rel(p.Accrued, N(r[8])) <= 16 * Eps && Rel(p.Clean, N(r[9])) <= 16 * Eps, "price " + string.Join(' ', r));
            BondDurationResult d = Calc.BondDuration(b, N(r[6]));
            Expect(Rel(d.Macaulay, N(r[10])) <= 256 * Eps && Rel(d.Modified, N(r[11])) <= 256 * Eps && Rel(d.Convexity, N(r[12])) <= 256 * Eps && Rel(d.PriceChange1Bp, N(r[13])) <= 256 * Eps, "duration " + string.Join(' ', r));
        }

        foreach (string[] r in Rows(root, "bonds.tsv", "yield"))
        {
            var b = new Bond(N(r[0]), N(r[1]), uint.Parse(r[2], CultureInfo.InvariantCulture), uint.Parse(r[3], CultureInfo.InvariantCulture), N(r[4]), N(r[5]));
            double y = Calc.BondYield(N(r[6]), b);
            double scale = Math.Abs(N(r[7])) + (1.0 / Calc.BondDuration(b, N(r[7])).Modified);
            Expect(Math.Abs(y - N(r[7])) <= 16 * Eps * scale, "yield " + string.Join(' ', r));
        }

        var zeros = Rows(root, "bonds.tsv", "zero");
        Expect(zeros.Count > 20, "zero rows");
        foreach (string[] r in zeros)
        {
            uint f = uint.Parse(r[1], CultureInfo.InvariantCulture);
            Expect(Rel(Calc.ZeroCouponPrice(N(r[0]), N(r[3]), f, N(r[2])), N(r[4])) <= 16 * Eps, "zero price " + string.Join(' ', r));
            Expect(Math.Abs(Calc.ZeroCouponYield(N(r[4]), N(r[0]), f, N(r[2])) - N(r[5])) <= 16 * Eps * (Math.Abs(N(r[5])) + (1.0 / N(r[2]))), "zero yield " + string.Join(' ', r));
        }

        var pairs = Rows(root, "daycount.tsv", "pair");
        Expect(pairs.Count == 2000, "pair rows");
        foreach (string[] r in pairs)
        {
            Date a = D(r, 0);
            Date b = D(r, 3);
            Expect(Calc.DaysBetween(a, b) == long.Parse(r[6], CultureInfo.InvariantCulture), "days " + string.Join(' ', r));
            for (int c = 0; c < 6; c++)
            {
                DayCountFactorResult f = Calc.DayCountFactor(a, b, (Convention)c);
                (long p, long q) = Fraction(r[7 + c]);
                Expect(f.Numerator * q == p * f.Denominator, "fraction " + c + " " + string.Join(' ', r));
                double exact = (double)p / q;
                Expect(Math.Abs(f.Factor - exact) <= 4 * Eps * Math.Abs(exact), "factor " + c + " " + string.Join(' ', r));
            }
        }

        var icma = Rows(root, "daycount.tsv", "icma");
        Expect(icma.Count == 300, "icma rows");
        foreach (string[] r in icma)
        {
            DayCountFactorResult f = Calc.DayCountFactor(D(r, 0), D(r, 3), Convention.ActualActualIcma, D(r, 6), uint.Parse(r[9], CultureInfo.InvariantCulture));
            (long p, long q) = Fraction(r[10]);
            Expect(f.Numerator * q == p * f.Denominator, "icma " + string.Join(' ', r));
        }

        var sample = new Bond(100, 0.05, 2, 10, 100, 1);
        Expect(Throws(() => Calc.BondPrice(sample with { Frequency = 0 }, 0.04)), "zero frequency");
        Expect(Throws(() => Calc.DaysBetween(new Date(2023, 2, 30), new Date(2023, 3, 1))), "bad date");
        Expect(Throws(() => Calc.DayCountFactor(new Date(2023, 1, 1), new Date(2023, 2, 1), (Convention)9)), "bad convention");
        Expect(Calc.IsLeapYear(2024) && !Calc.IsLeapYear(1900), "leap years");
        Expect(Math.Abs(Calc.BondPrice(new BondF32(100, 0.05f, 1, 1, 100, 1), 0f).Dirty - 105f) < 1e-3f, "f32 price");
    }

    private static bool Throws(Action action)
    {
        try
        {
            action();
        }
        catch (FiniteMathException e)
        {
            return e.Kind == ErrorKind.InvalidInput;
        }

        return false;
    }
}
