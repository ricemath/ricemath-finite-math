using System.Collections.Generic;
using System;
using System.Collections.Generic;
using System.Globalization;
using System.Text;

namespace RiceMath.FiniteMath;

/// <summary>A measured number: a value and its standard deviation.</summary>
/// <param name="Value">The nominal value.</param>
/// <param name="StdDev">The standard deviation, in the unit of the value. Zero is an exact input.</param>
public readonly record struct Measured(double Value, double StdDev)
{
    /// <summary>Makes an exact input: a standard deviation of zero.</summary>
    /// <param name="value">The exact value.</param>
    /// <returns>The measured number with a standard deviation of zero.</returns>
    public static Measured Exact(double value) => new(value, 0.0);

    /// <summary>Throws when the standard deviation is negative, infinite or not a number.</summary>
    /// <param name="function">The name of the method that checks.</param>
    /// <param name="name">The name of the input.</param>
    public void Check(string function, string name)
    {
        if (double.IsNaN(StdDev) || double.IsInfinity(StdDev) || StdDev < 0.0)
        {
            throw new FiniteMathException(function, ErrorKind.InvalidStdDev, "std_dev", "std_dev of " + name + " must be finite and not negative");
        }
    }
}

/// <summary>The result of a call with measured inputs: value, standard deviation, gradient and warnings.</summary>
public sealed class MeasuredResult
{
    private readonly double value;
    private readonly double stdDev;
    private readonly double[] gradient;

    internal MeasuredResult(string function, double value, double stdDev, double[] gradient, IReadOnlyList<string> warnings, string? unavailable)
    {
        Function = function;
        this.value = value;
        this.stdDev = stdDev;
        this.gradient = gradient;
        Warnings = warnings;
        Reason = unavailable ?? string.Empty;
        IsAvailable = unavailable is null;
    }

    /// <summary>Gets the name of the method that made the result.</summary>
    public string Function { get; }

    /// <summary>Gets a value that is true when the output has a value and a standard deviation.</summary>
    public bool IsAvailable { get; }

    /// <summary>Gets the reason why the output is unavailable, or an empty text.</summary>
    public string Reason { get; }

    /// <summary>Gets the near_limit warnings. Each one names an input. The list is empty when there is none.</summary>
    public IReadOnlyList<string> Warnings { get; }

    /// <summary>Gets the value. It has the bits of the plain call. Throws when the output is unavailable.</summary>
    public double Value => Available(value);

    /// <summary>Gets the standard deviation of the value. Throws when the output is unavailable.</summary>
    public double StdDev => Available(stdDev);

    /// <summary>Gets the partial derivatives, in the order of the inputs. Throws when the output is unavailable.</summary>
    public IReadOnlyList<double> Gradient => IsAvailable ? gradient : throw Unavailable();

    /// <summary>Shows the value, the standard deviation and the warnings.</summary>
    /// <returns>A text such as "1.5 +/- 0.1 (near_limit: rate)".</returns>
    public override string ToString()
    {
        CultureInfo c = CultureInfo.InvariantCulture;
        StringBuilder b = new();
        if (IsAvailable)
        {
            b.Append(value.ToString("R", c)).Append(" +/- ").Append(stdDev.ToString("R", c));
        }
        else
        {
            b.Append("unavailable: ").Append(Reason);
        }

        foreach (string w in Warnings)
        {
            b.Append(" (").Append(w).Append(')');
        }

        return b.ToString();
    }

    private double Available(double x) => IsAvailable ? x : throw Unavailable();

    private FiniteMathException Unavailable() => new(Function, ErrorKind.NoValue, string.Empty, Reason);
}

public static partial class Calc
{
    private static void CheckShape(string fn, int n, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr)
    {
        Check(fn, "value", n, value.Length);
        Check(fn, "std_dev", n, stdDev.Length);
        if (!corr.IsEmpty)
        {
            Check(fn, "corr", (long)n * n, corr.Length);
        }
    }

    private static unsafe MeasuredResult Finish(string fn, int code, Detail* d, double value, double stdDev, int note, double[] grad, string[] names)
    {
        if (code != 0)
        {
            throw Failure(fn, code, d);
        }

        List<string> warnings = [];
        int kind = note & 255;
        int pos = note >= 256 ? (note >> 8) - 1 : -1;
        if (kind == 1)
        {
            warnings.Add(pos >= 0 && pos < names.Length ? "near_limit: " + names[pos] : "near_limit");
        }

        if (kind == 2)
        {
            return new MeasuredResult(fn, double.NaN, double.NaN, grad, warnings, "the output has no finite standard deviation");
        }

        return new MeasuredResult(fn, value, stdDev, grad, warnings, null);
    }
}
