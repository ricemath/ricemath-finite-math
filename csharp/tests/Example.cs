using System;
using System.Globalization;
using System.IO;
using RiceMath.FiniteMath;

namespace RiceMath.FiniteMath.Tests;

/// <summary>The example of csharp/README.md.</summary>
internal static class Example
{
    internal static void Run(TextWriter output)
    {
        CultureInfo c = CultureInfo.InvariantCulture;

        // A loan of 200000 at 6 % a year, paid every month for 30 years.
        double payment = Calc.Pmt(0.06 / 12, 360, 200000.0, 0.0, When.End);
        output.WriteLine("Monthly payment: " + payment.ToString("F2", c));

        Period[] table = Calc.Schedule(0.06 / 12, 360, 200000.0);
        Period first = table[0];
        output.WriteLine("Payment 1: interest " + first.Interest.ToString("F2", c) + ", principal " + first.Principal.ToString("F2", c) + ", balance " + first.Balance.ToString("F2", c));

        try
        {
            Calc.Pmt(-1.0, 360, 200000.0, 0.0, When.End);
        }
        catch (FiniteMathException e)
        {
            output.WriteLine("Error kind: " + e.Kind);
            output.WriteLine("Input: " + e.Field);
            output.WriteLine("Reason: " + e.Reason);
        }
    }
}
