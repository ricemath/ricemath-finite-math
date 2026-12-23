using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using RiceMath.FiniteMath;

namespace RiceMath.FiniteMath.Tests;

/// <summary>Replays the fixtures of the repository through the C# methods.</summary>
internal static class Replay
{
    private static double[] Sl(double[] a, int from, int len)
    {
        int start = Math.Min(from, a.Length);
        int count = Math.Min(len, a.Length - start);
        double[] result = new double[count];
        Array.Copy(a, start, result, 0, count);
        return result;
    }

    private static float[] Fl(double[] a)
    {
        float[] result = new float[a.Length];
        for (int i = 0; i < a.Length; i++)
        {
            result[i] = (float)a[i];
        }

        return result;
    }

    private static double[] Wrap(double v) => [v];

    private static double[] Wrap(float v) => [v];

    private static double[] Wrap(bool v) => [v ? 1.0 : 0.0];

    private static double[] Wrap(double[] v) => v;

    private static double[] Wrap(float[] v)
    {
        double[] result = new double[v.Length];
        for (int i = 0; i < v.Length; i++)
        {
            result[i] = v[i];
        }

        return result;
    }

    private static double[] Rec(Period[] p, int number)
    {
        Period r = p[number - 1];
        return [r.Payment, r.Interest, r.Principal, r.Balance];
    }

    private static double[] Rec(PeriodF32[] p, int number)
    {
        PeriodF32 r = p[number - 1];
        return [r.Payment, r.Interest, r.Principal, r.Balance];
    }

    private static double Number(string text)
    {
        switch (text.ToLowerInvariant())
        {
            case "nan":
                return double.NaN;
            case "inf":
            case "+inf":
            case "infinity":
                return double.PositiveInfinity;
            case "-inf":
            case "-infinity":
                return double.NegativeInfinity;
            default:
                return double.Parse(text, CultureInfo.InvariantCulture);
        }
    }

    private static double[] List(string text)
    {
        if (text == "-")
        {
            return [];
        }

        string[] parts = text.Split(',');
        double[] result = new double[parts.Length];
        for (int i = 0; i < parts.Length; i++)
        {
            result[i] = Number(parts[i]);
        }

        return result;
    }

    private static string Normal(string s) => s.Replace("_", string.Empty).ToLowerInvariant();

    private static double[] Dispatch(string key, double[] a, When when)
    {
        return key switch
        {
            "f64:fv" => Wrap(Calc.Fv(a[0], a[1], a[2], a[3], when)),
            "f32:fv" => Wrap(Calc.Fv((float) a[0], (float) a[1], (float) a[2], (float) a[3], when)),
            "f64:pv" => Wrap(Calc.Pv(a[0], a[1], a[2], a[3], when)),
            "f32:pv" => Wrap(Calc.Pv((float) a[0], (float) a[1], (float) a[2], (float) a[3], when)),
            "f64:pmt" => Wrap(Calc.Pmt(a[0], a[1], a[2], a[3], when)),
            "f32:pmt" => Wrap(Calc.Pmt((float) a[0], (float) a[1], (float) a[2], (float) a[3], when)),
            "f64:nper" => Wrap(Calc.Nper(a[0], a[1], a[2], a[3], when)),
            "f32:nper" => Wrap(Calc.Nper((float) a[0], (float) a[1], (float) a[2], (float) a[3], when)),
            "f64:rate" => Wrap(Calc.Rate(a[0], a[1], a[2], a[3], when)),
            "f32:rate" => Wrap(Calc.Rate((float) a[0], (float) a[1], (float) a[2], (float) a[3], when)),
            "f64:ipmt" => Wrap(Calc.Ipmt(a[0], (uint)a[1], a[2], a[3], a[4], when)),
            "f32:ipmt" => Wrap(Calc.Ipmt((float) a[0], (uint)a[1], (float) a[2], (float) a[3], (float) a[4], when)),
            "f64:ppmt" => Wrap(Calc.Ppmt(a[0], (uint)a[1], a[2], a[3], a[4], when)),
            "f32:ppmt" => Wrap(Calc.Ppmt((float) a[0], (uint)a[1], (float) a[2], (float) a[3], (float) a[4], when)),
            "f64:simple_interest" => Wrap(Calc.SimpleInterest(a[0], a[1], a[2])),
            "f32:simple_interest" => Wrap(Calc.SimpleInterest((float) a[0], (float) a[1], (float) a[2])),
            "f64:compound_amount" => Wrap(Calc.CompoundAmount(a[0], a[1], (uint)a[2], a[3])),
            "f32:compound_amount" => Wrap(Calc.CompoundAmount((float) a[0], (float) a[1], (uint)a[2], (float) a[3])),
            "f64:continuous_amount" => Wrap(Calc.ContinuousAmount(a[0], a[1], a[2])),
            "f32:continuous_amount" => Wrap(Calc.ContinuousAmount((float) a[0], (float) a[1], (float) a[2])),
            "f64:effective_rate" => Wrap(Calc.EffectiveRate(a[0], (uint)a[1])),
            "f32:effective_rate" => Wrap(Calc.EffectiveRate((float) a[0], (uint)a[1])),
            "f64:nominal_rate" => Wrap(Calc.NominalRate(a[0], (uint)a[1])),
            "f32:nominal_rate" => Wrap(Calc.NominalRate((float) a[0], (uint)a[1])),
            "f64:time_to_multiple" => Wrap(Calc.TimeToMultiple(a[0], a[1])),
            "f32:time_to_multiple" => Wrap(Calc.TimeToMultiple((float) a[0], (float) a[1])),
            "f64:annuity_pv" => Wrap(Calc.AnnuityPv(a[0], a[1], a[2], when)),
            "f32:annuity_pv" => Wrap(Calc.AnnuityPv((float) a[0], (float) a[1], (float) a[2], when)),
            "f64:annuity_fv" => Wrap(Calc.AnnuityFv(a[0], a[1], a[2], when)),
            "f32:annuity_fv" => Wrap(Calc.AnnuityFv((float) a[0], (float) a[1], (float) a[2], when)),
            "f64:growing_annuity_pv" => Wrap(Calc.GrowingAnnuityPv(a[0], a[1], a[2], a[3])),
            "f32:growing_annuity_pv" => Wrap(Calc.GrowingAnnuityPv((float) a[0], (float) a[1], (float) a[2], (float) a[3])),
            "f64:perpetuity" => Wrap(Calc.Perpetuity(a[0], a[1], when)),
            "f32:perpetuity" => Wrap(Calc.Perpetuity((float) a[0], (float) a[1], when)),
            "f64:growing_perpetuity" => Wrap(Calc.GrowingPerpetuity(a[0], a[1], a[2])),
            "f32:growing_perpetuity" => Wrap(Calc.GrowingPerpetuity((float) a[0], (float) a[1], (float) a[2])),
            "f64:sinking_fund_payment" => Wrap(Calc.SinkingFundPayment(a[0], a[1], a[2], when)),
            "f32:sinking_fund_payment" => Wrap(Calc.SinkingFundPayment((float) a[0], (float) a[1], (float) a[2], when)),
            "f64:straight_line" => Wrap(Calc.StraightLine(a[0], a[1], (uint)a[2])),
            "f32:straight_line" => Wrap(Calc.StraightLine((float) a[0], (float) a[1], (uint)a[2])),
            "f64:declining_balance" => Wrap(Calc.DecliningBalance(a[0], a[1], (uint)a[2], (uint)a[3])),
            "f32:declining_balance" => Wrap(Calc.DecliningBalance((float) a[0], (float) a[1], (uint)a[2], (uint)a[3])),
            "f64:double_declining_balance" => Wrap(Calc.DoubleDecliningBalance(a[0], a[1], (uint)a[2], (uint)a[3])),
            "f32:double_declining_balance" => Wrap(Calc.DoubleDecliningBalance((float) a[0], (float) a[1], (uint)a[2], (uint)a[3])),
            "f64:sum_of_years_digits" => Wrap(Calc.SumOfYearsDigits(a[0], a[1], (uint)a[2], (uint)a[3])),
            "f32:sum_of_years_digits" => Wrap(Calc.SumOfYearsDigits((float) a[0], (float) a[1], (uint)a[2], (uint)a[3])),
            "f64:balance_after" => Wrap(Calc.BalanceAfter(a[0], (uint)a[1], a[2], (uint)a[3])),
            "f32:balance_after" => Wrap(Calc.BalanceAfter((float) a[0], (uint)a[1], (float) a[2], (uint)a[3])),
            "f64:total_interest" => Wrap(Calc.TotalInterest(a[0], (uint)a[1], a[2])),
            "f32:total_interest" => Wrap(Calc.TotalInterest((float) a[0], (uint)a[1], (float) a[2])),
            "f64:total_paid" => Wrap(Calc.TotalPaid(a[0], (uint)a[1], a[2])),
            "f32:total_paid" => Wrap(Calc.TotalPaid((float) a[0], (uint)a[1], (float) a[2])),
            "f64:npv" => Wrap(Calc.Npv(a[0], (Sl(a, 1, a.Length - 1)))),
            "f32:npv" => Wrap(Calc.Npv((float) a[0], Fl(Sl(a, 1, a.Length - 1)))),
            "f64:irr" => Wrap(Calc.Irr((Sl(a, 0, a.Length)))),
            "f32:irr" => Wrap(Calc.Irr(Fl(Sl(a, 0, a.Length)))),
            "f64:mirr" => Wrap(Calc.Mirr((Sl(a, 2, a.Length - 2)), a[0], a[1])),
            "f32:mirr" => Wrap(Calc.Mirr(Fl(Sl(a, 2, a.Length - 2)), (float) a[0], (float) a[1])),
            "f64:add" => Wrap(Calc.Add((int) a[0], (int) a[1], (Sl(a, 2, (int) a[0] * (int) a[1])), (Sl(a, 2 + (int) a[0] * (int) a[1], (int) a[0] * (int) a[1])))),
            "f32:add" => Wrap(Calc.Add((int) a[0], (int) a[1], Fl(Sl(a, 2, (int) a[0] * (int) a[1])), Fl(Sl(a, 2 + (int) a[0] * (int) a[1], (int) a[0] * (int) a[1])))),
            "f64:multiply" => Wrap(Calc.Multiply((int) a[0], (int) a[1], (int) a[2], (Sl(a, 3, (int) a[0] * (int) a[1])), (Sl(a, 3 + (int) a[0] * (int) a[1], (int) a[1] * (int) a[2])))),
            "f32:multiply" => Wrap(Calc.Multiply((int) a[0], (int) a[1], (int) a[2], Fl(Sl(a, 3, (int) a[0] * (int) a[1])), Fl(Sl(a, 3 + (int) a[0] * (int) a[1], (int) a[1] * (int) a[2])))),
            "f64:power" => Wrap(Calc.Power((int) a[0], (Sl(a, 2, (int) a[0] * (int) a[0])), (uint)a[1])),
            "f32:power" => Wrap(Calc.Power((int) a[0], Fl(Sl(a, 2, (int) a[0] * (int) a[0])), (uint)a[1])),
            "f64:determinant" => Wrap(Calc.Determinant((int) a[0], (Sl(a, 1, (int) a[0] * (int) a[0])))),
            "f32:determinant" => Wrap(Calc.Determinant((int) a[0], Fl(Sl(a, 1, (int) a[0] * (int) a[0])))),
            "f64:solve" => Wrap(Calc.Solve((int) a[0], (Sl(a, 1, (int) a[0] * (int) a[0])), (Sl(a, 1 + (int) a[0] * (int) a[0], (int) a[0])))),
            "f32:solve" => Wrap(Calc.Solve((int) a[0], Fl(Sl(a, 1, (int) a[0] * (int) a[0])), Fl(Sl(a, 1 + (int) a[0] * (int) a[0], (int) a[0])))),
            "f64:inverse" => Wrap(Calc.Inverse((int) a[0], (Sl(a, 1, (int) a[0] * (int) a[0])))),
            "f32:inverse" => Wrap(Calc.Inverse((int) a[0], Fl(Sl(a, 1, (int) a[0] * (int) a[0])))),
            "f64:is_row_stochastic" => Wrap(Calc.IsRowStochastic((int) a[0], (Sl(a, 2, (int) a[0] * (int) a[0])), a[1])),
            "f32:is_row_stochastic" => Wrap(Calc.IsRowStochastic((int) a[0], Fl(Sl(a, 2, (int) a[0] * (int) a[0])), (float) a[1])),
            "f64:distribution_after" => Wrap(Calc.DistributionAfter((int) a[0], (Sl(a, 2, (int) a[0] * (int) a[0])), (Sl(a, 2 + (int) a[0] * (int) a[0], (int) a[0])), (uint)a[1])),
            "f32:distribution_after" => Wrap(Calc.DistributionAfter((int) a[0], Fl(Sl(a, 2, (int) a[0] * (int) a[0])), Fl(Sl(a, 2 + (int) a[0] * (int) a[0], (int) a[0])), (uint)a[1])),
            "f64:stationary_distribution" => Wrap(Calc.StationaryDistribution((int) a[0], (Sl(a, 1, (int) a[0] * (int) a[0])))),
            "f32:stationary_distribution" => Wrap(Calc.StationaryDistribution((int) a[0], Fl(Sl(a, 1, (int) a[0] * (int) a[0])))),
            "f64:fundamental_matrix" => Wrap(Calc.FundamentalMatrix((int) a[0], (Sl(a, 1, (int) a[0] * (int) a[0])))),
            "f32:fundamental_matrix" => Wrap(Calc.FundamentalMatrix((int) a[0], Fl(Sl(a, 1, (int) a[0] * (int) a[0])))),
            "f64:expected_steps" => Wrap(Calc.ExpectedSteps((int) a[0], (Sl(a, 1, (int) a[0] * (int) a[0])))),
            "f32:expected_steps" => Wrap(Calc.ExpectedSteps((int) a[0], Fl(Sl(a, 1, (int) a[0] * (int) a[0])))),
            "f64:absorption_probabilities" => Wrap(Calc.AbsorptionProbabilities((int) a[0], (int) a[1], (Sl(a, 2, (int) a[0] * (int) a[0])), (Sl(a, 2 + (int) a[0] * (int) a[0], (int) a[0] * (int) a[1])))),
            "f32:absorption_probabilities" => Wrap(Calc.AbsorptionProbabilities((int) a[0], (int) a[1], Fl(Sl(a, 2, (int) a[0] * (int) a[0])), Fl(Sl(a, 2 + (int) a[0] * (int) a[0], (int) a[0] * (int) a[1])))),
            "f64:schedule" => Wrap(Rec(Calc.Schedule(a[0], (uint)a[1], a[2]), (int) a[3])),
            "f32:schedule" => Wrap(Rec(Calc.Schedule((float) a[0], (uint)a[1], (float) a[2]), (int) a[3])),
            _ => throw new InvalidOperationException("no replay for " + key),
        };
    }

    internal static string? FindRoot()
    {
        string? dir = AppContext.BaseDirectory;
        while (dir != null)
        {
            if (File.Exists(Path.Combine(dir, "capi", "include", "ricemath_finite_math.h")))
            {
                return dir;
            }

            dir = Path.GetDirectoryName(dir);
        }

        return null;
    }

    internal static int Run(string file, bool f32, List<string> failures, HashSet<string> seen, int every = 1, int offset = 0)
    {
        string root = FindRoot() ?? throw new InvalidOperationException("repository root not found");
        double eps = f32 ? Math.Pow(2, -23) : Math.Pow(2, -52);
        int rows = 0;
        int line = 0;
        foreach (string text in File.ReadLines(Path.Combine(root, "tests", "fixtures", file)))
        {
            if (text.StartsWith('#') || text.StartsWith("function", StringComparison.Ordinal) || text.Trim().Length == 0)
            {
                continue;
            }

            line++;
            if ((line + offset) % every != 0)
            {
                continue;
            }

            string[] f = text.Split('\t');
            string name = f[0];
            string key = (f32 ? "f32:" : "f64:") + name;
            When when = f[2] == "begin" ? When.Begin : When.End;
            double[] a = List(f[3]);
            string id = file + " " + name + " case " + f[1];
            seen.Add(key);
            rows++;
            if (f[4].StartsWith("err:", StringComparison.Ordinal))
            {
                string[] tag = f[4].Split(':');
                try
                {
                    Dispatch(key, a, when);
                    failures.Add(id + ": expected error " + tag[1] + ", got a value");
                }
                catch (FiniteMathException e)
                {
                    if (Normal(e.Kind.ToString()) != Normal(tag[1]))
                    {
                        failures.Add(id + ": expected error " + tag[1] + ", got " + e.Kind);
                    }
                    else if (tag.Length > 2 && e.Field.Length > 0 && Normal(e.Field) != Normal(tag[2]))
                    {
                        failures.Add(id + ": expected input " + tag[2] + ", got " + e.Field);
                    }
                }

                continue;
            }

            double[] o = List(f[4]);
            double[] scale = List(f[5]);
            double k = Number(f[6]);
            double[] y;
            try
            {
                y = Dispatch(key, a, when);
            }
            catch (FiniteMathException e)
            {
                failures.Add(id + ": unexpected " + e.Message);
                continue;
            }

            if (y.Length != o.Length)
            {
                failures.Add(id + ": length " + y.Length + " differs from " + o.Length);
                continue;
            }

            for (int i = 0; i < o.Length; i++)
            {
                double s = scale.Length == 1 ? scale[0] : scale[i];
                double err = Math.Abs(y[i] - o[i]);
                if (!(err <= k * eps * s))
                {
                    failures.Add(id + " element " + i + ": got " + y[i] + ", fixture " + o[i] + ", tolerance " + (k * eps * s));
                }
            }
        }

        return rows;
    }
}
