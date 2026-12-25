using System;

namespace RiceMath.FiniteMath;

/// <summary>Present value and rate of return for cash flows on dates (XNPV and XIRR).</summary>
public static partial class Calc
{
    /// <summary>The day number of a date, as the C library takes it. A <see cref="DateTime"/> is cut to its day.</summary>
    private static long Day(DateOnly d) => d.DayNumber;

    private static long[] Days(ReadOnlySpan<DateOnly> dates)
    {
        var r = new long[dates.Length];
        for (int i = 0; i < r.Length; i++) { r[i] = Day(dates[i]); }
        return r;
    }

    private static long[] Days(ReadOnlySpan<DateTime> dates)
    {
        var r = new long[dates.Length];
        for (int i = 0; i < r.Length; i++) { r[i] = Day(DateOnly.FromDateTime(dates[i])); }
        return r;
    }

    /// <summary>Calls rm_finite_npv_dated: present value of amounts at times in years.</summary>
    public static unsafe double NpvDated(double rate, ReadOnlySpan<double> amounts, ReadOnlySpan<double> times)
    {
        double value = 0; double dummy = 0; Detail d = default; int code;
        fixed (double* pa = amounts) fixed (double* pt = times)
        {
            code = Native.NpvDated(rate, pa == null ? &dummy : pa, pt == null ? &dummy : pt, (nuint)amounts.Length, &value, &d);
        }
        if (code != 0) { throw Failure("NpvDated", code, &d); }
        return value;
    }

    /// <summary>Calls rm_finite_irr_dated: the rate near 0 where the present value is 0.</summary>
    public static unsafe double IrrDated(ReadOnlySpan<double> amounts, ReadOnlySpan<double> times)
    {
        double value = 0; double dummy = 0; Detail d = default; int code;
        fixed (double* pa = amounts) fixed (double* pt = times)
        {
            code = Native.IrrDated(pa == null ? &dummy : pa, pt == null ? &dummy : pt, (nuint)amounts.Length, &value, &d);
        }
        if (code != 0) { throw Failure("IrrDated", code, &d); }
        return value;
    }

    /// <summary>Calls rm_finite_xnpv: present value with a 365-day year, day numbers from any fixed day.</summary>
    public static unsafe double Xnpv(double rate, ReadOnlySpan<double> amounts, ReadOnlySpan<long> dayNumbers)
    {
        double value = 0; double dummy = 0; long ldummy = 0; Detail d = default; int code;
        fixed (double* pa = amounts) fixed (long* pd = dayNumbers)
        {
            code = Native.Xnpv(rate, pa == null ? &dummy : pa, pd == null ? &ldummy : pd, (nuint)amounts.Length, &value, &d);
        }
        if (code != 0) { throw Failure("Xnpv", code, &d); }
        return value;
    }

    /// <summary>As <see cref="Xnpv(double, ReadOnlySpan{double}, ReadOnlySpan{long})"/> with dates.</summary>
    public static double Xnpv(double rate, ReadOnlySpan<double> amounts, ReadOnlySpan<DateOnly> dates) => Xnpv(rate, amounts, Days(dates));

    /// <summary>As Xnpv with dates; a time of day is cut.</summary>
    public static double Xnpv(double rate, ReadOnlySpan<double> amounts, ReadOnlySpan<DateTime> dates) => Xnpv(rate, amounts, Days(dates));

    /// <summary>Calls rm_finite_xnpv_with: as Xnpv with yearDays days in a year.</summary>
    public static unsafe double XnpvWith(double rate, ReadOnlySpan<double> amounts, ReadOnlySpan<long> dayNumbers, double yearDays)
    {
        double value = 0; double dummy = 0; long ldummy = 0; Detail d = default; int code;
        fixed (double* pa = amounts) fixed (long* pd = dayNumbers)
        {
            code = Native.XnpvWith(rate, pa == null ? &dummy : pa, pd == null ? &ldummy : pd, (nuint)amounts.Length, yearDays, &value, &d);
        }
        if (code != 0) { throw Failure("XnpvWith", code, &d); }
        return value;
    }

    /// <summary>Calls rm_finite_xirr: the rate nearest to guess where the present value is 0.</summary>
    public static unsafe double Xirr(ReadOnlySpan<double> amounts, ReadOnlySpan<long> dayNumbers, double guess)
    {
        double value = 0; double dummy = 0; long ldummy = 0; Detail d = default; int code;
        fixed (double* pa = amounts) fixed (long* pd = dayNumbers)
        {
            code = Native.Xirr(pa == null ? &dummy : pa, pd == null ? &ldummy : pd, (nuint)amounts.Length, guess, &value, &d);
        }
        if (code != 0) { throw Failure("Xirr", code, &d); }
        return value;
    }

    /// <summary>As Xirr with dates.</summary>
    public static double Xirr(ReadOnlySpan<double> amounts, ReadOnlySpan<DateOnly> dates, double guess) => Xirr(amounts, Days(dates), guess);

    /// <summary>As Xirr with dates; a time of day is cut.</summary>
    public static double Xirr(ReadOnlySpan<double> amounts, ReadOnlySpan<DateTime> dates, double guess) => Xirr(amounts, Days(dates), guess);

    /// <summary>Calls rm_finite_xirr_all: all rates between low and high (at most maxRoots).</summary>
    public static unsafe double[] XirrAll(ReadOnlySpan<double> amounts, ReadOnlySpan<long> dayNumbers, double low, double high, int maxRoots = 16)
    {
        if (maxRoots < 0) { throw new FiniteMathException("XirrAll", ErrorKind.InvalidInput, "maxRoots", "must not be negative"); }
        double dummy = 0; long ldummy = 0; Detail d = default; int code; nuint found = 0;
        var roots = new double[Math.Max(maxRoots, 1)];
        fixed (double* pa = amounts) fixed (long* pd = dayNumbers) fixed (double* pr = roots)
        {
            code = Native.XirrAll(pa == null ? &dummy : pa, pd == null ? &ldummy : pd, (nuint)amounts.Length, low, high, pr, (nuint)maxRoots, &found, &d);
        }
        if (code != 0) { throw Failure("XirrAll", code, &d); }
        return roots[..(int)found];
    }

    /// <summary>Calls rm_finite_xnpv_u: the present value and its standard deviation (independent inputs).</summary>
    public static unsafe (double Value, double StdDev) XnpvU(double rate, double rateStdDev, ReadOnlySpan<double> amounts, ReadOnlySpan<double> amountStdDevs, ReadOnlySpan<long> dayNumbers)
    {
        double value = 0; double sd = 0; double dummy = 0; long ldummy = 0; Detail d = default; int code;
        fixed (double* pa = amounts) fixed (double* ps = amountStdDevs) fixed (long* pd = dayNumbers)
        {
            code = Native.XnpvU(rate, rateStdDev, pa == null ? &dummy : pa, ps == null ? &dummy : ps, pd == null ? &ldummy : pd, (nuint)amounts.Length, &value, &sd, &d);
        }
        if (code != 0) { throw Failure("XnpvU", code, &d); }
        return (value, sd);
    }

    /// <summary>Calls rm_finite_xirr_u: the rate and its standard deviation (independent inputs).</summary>
    public static unsafe (double Value, double StdDev) XirrU(ReadOnlySpan<double> amounts, ReadOnlySpan<double> amountStdDevs, ReadOnlySpan<long> dayNumbers, double guess)
    {
        double value = 0; double sd = 0; double dummy = 0; long ldummy = 0; Detail d = default; int code;
        fixed (double* pa = amounts) fixed (double* ps = amountStdDevs) fixed (long* pd = dayNumbers)
        {
            code = Native.XirrU(pa == null ? &dummy : pa, ps == null ? &dummy : ps, pd == null ? &ldummy : pd, (nuint)amounts.Length, guess, &value, &sd, &d);
        }
        if (code != 0) { throw Failure("XirrU", code, &d); }
        return (value, sd);
    }

    /// <summary>Calls rm_finite_npv_dated_f32: present value of amounts at times in years.</summary>
    public static unsafe float NpvDated(float rate, ReadOnlySpan<float> amounts, ReadOnlySpan<float> times)
    {
        float value = 0; float dummy = 0; Detail d = default; int code;
        fixed (float* pa = amounts) fixed (float* pt = times)
        {
            code = Native.NpvDatedF32(rate, pa == null ? &dummy : pa, pt == null ? &dummy : pt, (nuint)amounts.Length, &value, &d);
        }
        if (code != 0) { throw Failure("NpvDated", code, &d); }
        return value;
    }

    /// <summary>Calls rm_finite_irr_dated_f32: the rate near 0 where the present value is 0.</summary>
    public static unsafe float IrrDated(ReadOnlySpan<float> amounts, ReadOnlySpan<float> times)
    {
        float value = 0; float dummy = 0; Detail d = default; int code;
        fixed (float* pa = amounts) fixed (float* pt = times)
        {
            code = Native.IrrDatedF32(pa == null ? &dummy : pa, pt == null ? &dummy : pt, (nuint)amounts.Length, &value, &d);
        }
        if (code != 0) { throw Failure("IrrDated", code, &d); }
        return value;
    }

    /// <summary>Calls rm_finite_xnpv_f32: present value with a 365-day year, day numbers from any fixed day.</summary>
    public static unsafe float Xnpv(float rate, ReadOnlySpan<float> amounts, ReadOnlySpan<long> dayNumbers)
    {
        float value = 0; float dummy = 0; long ldummy = 0; Detail d = default; int code;
        fixed (float* pa = amounts) fixed (long* pd = dayNumbers)
        {
            code = Native.XnpvF32(rate, pa == null ? &dummy : pa, pd == null ? &ldummy : pd, (nuint)amounts.Length, &value, &d);
        }
        if (code != 0) { throw Failure("Xnpv", code, &d); }
        return value;
    }

    /// <summary>As <see cref="Xnpv(float, ReadOnlySpan{float}, ReadOnlySpan{long})"/> with dates.</summary>
    public static float Xnpv(float rate, ReadOnlySpan<float> amounts, ReadOnlySpan<DateOnly> dates) => Xnpv(rate, amounts, Days(dates));

    /// <summary>As Xnpv with dates; a time of day is cut.</summary>
    public static float Xnpv(float rate, ReadOnlySpan<float> amounts, ReadOnlySpan<DateTime> dates) => Xnpv(rate, amounts, Days(dates));

    /// <summary>Calls rm_finite_xnpv_with_f32: as Xnpv with yearDays days in a year.</summary>
    public static unsafe float XnpvWith(float rate, ReadOnlySpan<float> amounts, ReadOnlySpan<long> dayNumbers, float yearDays)
    {
        float value = 0; float dummy = 0; long ldummy = 0; Detail d = default; int code;
        fixed (float* pa = amounts) fixed (long* pd = dayNumbers)
        {
            code = Native.XnpvWithF32(rate, pa == null ? &dummy : pa, pd == null ? &ldummy : pd, (nuint)amounts.Length, yearDays, &value, &d);
        }
        if (code != 0) { throw Failure("XnpvWith", code, &d); }
        return value;
    }

    /// <summary>Calls rm_finite_xirr_f32: the rate nearest to guess where the present value is 0.</summary>
    public static unsafe float Xirr(ReadOnlySpan<float> amounts, ReadOnlySpan<long> dayNumbers, float guess)
    {
        float value = 0; float dummy = 0; long ldummy = 0; Detail d = default; int code;
        fixed (float* pa = amounts) fixed (long* pd = dayNumbers)
        {
            code = Native.XirrF32(pa == null ? &dummy : pa, pd == null ? &ldummy : pd, (nuint)amounts.Length, guess, &value, &d);
        }
        if (code != 0) { throw Failure("Xirr", code, &d); }
        return value;
    }

    /// <summary>As Xirr with dates.</summary>
    public static float Xirr(ReadOnlySpan<float> amounts, ReadOnlySpan<DateOnly> dates, float guess) => Xirr(amounts, Days(dates), guess);

    /// <summary>As Xirr with dates; a time of day is cut.</summary>
    public static float Xirr(ReadOnlySpan<float> amounts, ReadOnlySpan<DateTime> dates, float guess) => Xirr(amounts, Days(dates), guess);

    /// <summary>Calls rm_finite_xirr_all_f32: all rates between low and high (at most maxRoots).</summary>
    public static unsafe float[] XirrAll(ReadOnlySpan<float> amounts, ReadOnlySpan<long> dayNumbers, float low, float high, int maxRoots = 16)
    {
        if (maxRoots < 0) { throw new FiniteMathException("XirrAll", ErrorKind.InvalidInput, "maxRoots", "must not be negative"); }
        float dummy = 0; long ldummy = 0; Detail d = default; int code; nuint found = 0;
        var roots = new float[Math.Max(maxRoots, 1)];
        fixed (float* pa = amounts) fixed (long* pd = dayNumbers) fixed (float* pr = roots)
        {
            code = Native.XirrAllF32(pa == null ? &dummy : pa, pd == null ? &ldummy : pd, (nuint)amounts.Length, low, high, pr, (nuint)maxRoots, &found, &d);
        }
        if (code != 0) { throw Failure("XirrAll", code, &d); }
        return roots[..(int)found];
    }

    /// <summary>Calls rm_finite_xnpv_u_f32: the present value and its standard deviation (independent inputs).</summary>
    public static unsafe (float Value, float StdDev) XnpvU(float rate, float rateStdDev, ReadOnlySpan<float> amounts, ReadOnlySpan<float> amountStdDevs, ReadOnlySpan<long> dayNumbers)
    {
        float value = 0; float sd = 0; float dummy = 0; long ldummy = 0; Detail d = default; int code;
        fixed (float* pa = amounts) fixed (float* ps = amountStdDevs) fixed (long* pd = dayNumbers)
        {
            code = Native.XnpvUF32(rate, rateStdDev, pa == null ? &dummy : pa, ps == null ? &dummy : ps, pd == null ? &ldummy : pd, (nuint)amounts.Length, &value, &sd, &d);
        }
        if (code != 0) { throw Failure("XnpvU", code, &d); }
        return (value, sd);
    }

    /// <summary>Calls rm_finite_xirr_u_f32: the rate and its standard deviation (independent inputs).</summary>
    public static unsafe (float Value, float StdDev) XirrU(ReadOnlySpan<float> amounts, ReadOnlySpan<float> amountStdDevs, ReadOnlySpan<long> dayNumbers, float guess)
    {
        float value = 0; float sd = 0; float dummy = 0; long ldummy = 0; Detail d = default; int code;
        fixed (float* pa = amounts) fixed (float* ps = amountStdDevs) fixed (long* pd = dayNumbers)
        {
            code = Native.XirrUF32(pa == null ? &dummy : pa, ps == null ? &dummy : ps, pd == null ? &ldummy : pd, (nuint)amounts.Length, guess, &value, &sd, &d);
        }
        if (code != 0) { throw Failure("XirrU", code, &d); }
        return (value, sd);
    }

}
