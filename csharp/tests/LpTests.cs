using System;
using System.Collections.Generic;
using System.IO;
using System.Numerics;
using RiceMath.FiniteMath;

namespace RiceMath.FiniteMath.Tests;

/// <summary>Replays tests/data/simplex_cases.tsv through the C# linear programming calls.</summary>
internal static class LpTests
{
    private static Fraction Fr(string s)
    {
        string[] p = s.Split('/');
        return p.Length == 2 ? new Fraction(long.Parse(p[0]), long.Parse(p[1])) : Fraction.Of(long.Parse(p[0]));
    }

    private static Fraction[] List(string s)
    {
        var r = new List<Fraction>();
        foreach (string t in s.Split(' ', StringSplitOptions.RemoveEmptyEntries))
        {
            r.Add(Fr(t));
        }

        return [.. r];
    }

    private static bool Binary(Fraction[] v)
    {
        foreach (Fraction f in v)
        {
            if ((f.Den & (f.Den - 1)) != 0)
            {
                return false;
            }
        }

        return true;
    }

    internal static void Run(Action<string> fail, string root)
    {
        int count = 0;
        foreach (string line in File.ReadAllLines(Path.Combine(root, "tests", "data", "simplex_cases.tsv")))
        {
            if (line.StartsWith('#'))
            {
                continue;
            }

            string[] f = line.Split('\t');
            LpSense sense = f[1] == "max" ? LpSense.Maximize : LpSense.Minimize;
            Fraction[] c = List(f[4]);
            Fraction[] a = List(f[5]);
            Fraction[] b = List(f[7]);
            var rel = new List<LpRelation>();
            foreach (string r in f[6].Split(' '))
            {
                rel.Add(r == "<=" ? LpRelation.Le : r == ">=" ? LpRelation.Ge : LpRelation.Eq);
            }

            LpExactResult e = LinearProgramming.SolveExact(sense, c, a, [.. rel], b);
            LpStatus want = f[0] == "opt" ? LpStatus.Optimal : f[0] == "infeasible" ? LpStatus.Infeasible : LpStatus.Unbounded;
            if (e.Status != want)
            {
                fail("lp status " + line);
                continue;
            }

            if (want == LpStatus.Optimal && e.Objective != Fr(f[8]))
            {
                fail("lp objective " + line);
            }

            count++;
            if (!Binary(c) || !Binary(a) || !Binary(b))
            {
                continue;
            }

            LpResult d = LinearProgramming.Solve(sense, Array.ConvertAll(c, x => x.ToDouble()), Array.ConvertAll(a, x => x.ToDouble()), [.. rel], Array.ConvertAll(b, x => x.ToDouble()));
            if (d.Status != want || (want == LpStatus.Optimal && Math.Abs(d.Objective - Fr(f[8]).ToDouble()) > 1e-9 * Math.Max(1, Math.Abs(d.Objective))))
            {
                fail("lp double " + line);
            }
        }

        if (count < 120)
        {
            fail("lp: too few cases");
        }

        Fraction[] tc = [Fraction.Of(3), Fraction.Of(5)];
        Fraction[] ta = [Fraction.Of(1), Fraction.Of(0), Fraction.Of(0), Fraction.Of(2), Fraction.Of(3), Fraction.Of(2)];
        LpRelation[] tr = [LpRelation.Le, LpRelation.Le, LpRelation.Le];
        Fraction[] tb = [Fraction.Of(4), Fraction.Of(12), Fraction.Of(18)];
        int seen = 0;
        LpStatus st = LinearProgramming.SolveSteps(LpSense.Maximize, tc, ta, tr, tb, s => { seen++; return false; });
        if (st != LpStatus.Optimal || seen < 2)
        {
            fail("lp steps");
        }

        try
        {
            LinearProgramming.SolveSteps(LpSense.Maximize, tc, ta, tr, tb, s => throw new InvalidOperationException("boom"));
            fail("lp callback exception was lost");
        }
        catch (InvalidOperationException ex) when (ex.Message == "boom")
        {
        }

        try
        {
            LinearProgramming.SolveExact(LpSense.Maximize, tc, [Fraction.Of(1)], tr, tb);
            fail("lp invalid input accepted");
        }
        catch (FiniteMathException)
        {
        }
    }
}
