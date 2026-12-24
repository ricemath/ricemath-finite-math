using System;

namespace RiceMath.FiniteMath;

public static partial class Calc
{
    /// <summary>Calls Fv with one measured number for each real input.</summary>
    /// <param name="rate">The rate.</param>
    /// <param name="nper">The nper.</param>
    /// <param name="pmt">The pmt.</param>
    /// <param name="pv">The pv.</param>
    /// <param name="when">The when.</param>
    /// <returns>The value, the standard deviation and the gradient of the result.</returns>
    public static MeasuredResult Fv(Measured rate, Measured nper, Measured pmt, Measured pv, When when = When.End)
    {
        rate.Check("Fv", "rate");
        nper.Check("Fv", "nper");
        pmt.Check("Fv", "pmt");
        pv.Check("Fv", "pv");
        Span<double> v = [rate.Value, nper.Value, pmt.Value, pv.Value];
        Span<double> s = [rate.StdDev, nper.StdDev, pmt.StdDev, pv.StdDev];
        return FvPropagate(v, s, default, when);
    }

    /// <summary>Calls Fv with spans and a correlation matrix.</summary>
    /// <param name="value">The real inputs, in the order of the plain call.</param>
    /// <param name="stdDev">The standard deviations, in the same order.</param>
    /// <param name="corr">The correlation matrix, row by row, or an empty span for the identity.</param>
    /// <param name="when">The when.</param>
    /// <returns>The value, the standard deviation and the gradient of the result.</returns>
    public static unsafe MeasuredResult FvPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr, When when = When.End)
    {
        string[] names = ["rate", "nper", "pmt", "pv"];
        CheckShape("Fv", names.Length, value, stdDev, corr);
        double[] grad = new double[names.Length];
        double outValue = 0;
        double outStdDev = 0;
        int note = 0;
        Detail d = default;
        int code;
        fixed (double* pv = value, ps = stdDev, pc = corr, pg = grad)
        {
            code = Native.FvPropagate(pv, ps, corr.IsEmpty ? null : pc, (int)when, &outValue, &outStdDev, &note, pg, &d);
        }

        return Finish("Fv", code, &d, outValue, outStdDev, note, grad, names);
    }

    /// <summary>Calls Pv with one measured number for each real input.</summary>
    /// <param name="rate">The rate.</param>
    /// <param name="nper">The nper.</param>
    /// <param name="pmt">The pmt.</param>
    /// <param name="fv">The fv.</param>
    /// <param name="when">The when.</param>
    /// <returns>The value, the standard deviation and the gradient of the result.</returns>
    public static MeasuredResult Pv(Measured rate, Measured nper, Measured pmt, Measured fv, When when = When.End)
    {
        rate.Check("Pv", "rate");
        nper.Check("Pv", "nper");
        pmt.Check("Pv", "pmt");
        fv.Check("Pv", "fv");
        Span<double> v = [rate.Value, nper.Value, pmt.Value, fv.Value];
        Span<double> s = [rate.StdDev, nper.StdDev, pmt.StdDev, fv.StdDev];
        return PvPropagate(v, s, default, when);
    }

    /// <summary>Calls Pv with spans and a correlation matrix.</summary>
    /// <param name="value">The real inputs, in the order of the plain call.</param>
    /// <param name="stdDev">The standard deviations, in the same order.</param>
    /// <param name="corr">The correlation matrix, row by row, or an empty span for the identity.</param>
    /// <param name="when">The when.</param>
    /// <returns>The value, the standard deviation and the gradient of the result.</returns>
    public static unsafe MeasuredResult PvPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr, When when = When.End)
    {
        string[] names = ["rate", "nper", "pmt", "fv"];
        CheckShape("Pv", names.Length, value, stdDev, corr);
        double[] grad = new double[names.Length];
        double outValue = 0;
        double outStdDev = 0;
        int note = 0;
        Detail d = default;
        int code;
        fixed (double* pv = value, ps = stdDev, pc = corr, pg = grad)
        {
            code = Native.PvPropagate(pv, ps, corr.IsEmpty ? null : pc, (int)when, &outValue, &outStdDev, &note, pg, &d);
        }

        return Finish("Pv", code, &d, outValue, outStdDev, note, grad, names);
    }

    /// <summary>Calls Pmt with one measured number for each real input.</summary>
    /// <param name="rate">The rate.</param>
    /// <param name="nper">The nper.</param>
    /// <param name="pv">The pv.</param>
    /// <param name="fv">The fv.</param>
    /// <param name="when">The when.</param>
    /// <returns>The value, the standard deviation and the gradient of the result.</returns>
    public static MeasuredResult Pmt(Measured rate, Measured nper, Measured pv, Measured fv, When when = When.End)
    {
        rate.Check("Pmt", "rate");
        nper.Check("Pmt", "nper");
        pv.Check("Pmt", "pv");
        fv.Check("Pmt", "fv");
        Span<double> v = [rate.Value, nper.Value, pv.Value, fv.Value];
        Span<double> s = [rate.StdDev, nper.StdDev, pv.StdDev, fv.StdDev];
        return PmtPropagate(v, s, default, when);
    }

    /// <summary>Calls Pmt with spans and a correlation matrix.</summary>
    /// <param name="value">The real inputs, in the order of the plain call.</param>
    /// <param name="stdDev">The standard deviations, in the same order.</param>
    /// <param name="corr">The correlation matrix, row by row, or an empty span for the identity.</param>
    /// <param name="when">The when.</param>
    /// <returns>The value, the standard deviation and the gradient of the result.</returns>
    public static unsafe MeasuredResult PmtPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr, When when = When.End)
    {
        string[] names = ["rate", "nper", "pv", "fv"];
        CheckShape("Pmt", names.Length, value, stdDev, corr);
        double[] grad = new double[names.Length];
        double outValue = 0;
        double outStdDev = 0;
        int note = 0;
        Detail d = default;
        int code;
        fixed (double* pv = value, ps = stdDev, pc = corr, pg = grad)
        {
            code = Native.PmtPropagate(pv, ps, corr.IsEmpty ? null : pc, (int)when, &outValue, &outStdDev, &note, pg, &d);
        }

        return Finish("Pmt", code, &d, outValue, outStdDev, note, grad, names);
    }

    /// <summary>Calls Nper with one measured number for each real input.</summary>
    /// <param name="rate">The rate.</param>
    /// <param name="pmt">The pmt.</param>
    /// <param name="pv">The pv.</param>
    /// <param name="fv">The fv.</param>
    /// <param name="when">The when.</param>
    /// <returns>The value, the standard deviation and the gradient of the result.</returns>
    public static MeasuredResult Nper(Measured rate, Measured pmt, Measured pv, Measured fv, When when = When.End)
    {
        rate.Check("Nper", "rate");
        pmt.Check("Nper", "pmt");
        pv.Check("Nper", "pv");
        fv.Check("Nper", "fv");
        Span<double> v = [rate.Value, pmt.Value, pv.Value, fv.Value];
        Span<double> s = [rate.StdDev, pmt.StdDev, pv.StdDev, fv.StdDev];
        return NperPropagate(v, s, default, when);
    }

    /// <summary>Calls Nper with spans and a correlation matrix.</summary>
    /// <param name="value">The real inputs, in the order of the plain call.</param>
    /// <param name="stdDev">The standard deviations, in the same order.</param>
    /// <param name="corr">The correlation matrix, row by row, or an empty span for the identity.</param>
    /// <param name="when">The when.</param>
    /// <returns>The value, the standard deviation and the gradient of the result.</returns>
    public static unsafe MeasuredResult NperPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr, When when = When.End)
    {
        string[] names = ["rate", "pmt", "pv", "fv"];
        CheckShape("Nper", names.Length, value, stdDev, corr);
        double[] grad = new double[names.Length];
        double outValue = 0;
        double outStdDev = 0;
        int note = 0;
        Detail d = default;
        int code;
        fixed (double* pv = value, ps = stdDev, pc = corr, pg = grad)
        {
            code = Native.NperPropagate(pv, ps, corr.IsEmpty ? null : pc, (int)when, &outValue, &outStdDev, &note, pg, &d);
        }

        return Finish("Nper", code, &d, outValue, outStdDev, note, grad, names);
    }

    /// <summary>Calls Rate with one measured number for each real input.</summary>
    /// <param name="nper">The nper.</param>
    /// <param name="pmt">The pmt.</param>
    /// <param name="pv">The pv.</param>
    /// <param name="fv">The fv.</param>
    /// <param name="when">The when.</param>
    /// <returns>The value, the standard deviation and the gradient of the result.</returns>
    public static MeasuredResult Rate(Measured nper, Measured pmt, Measured pv, Measured fv, When when = When.End)
    {
        nper.Check("Rate", "nper");
        pmt.Check("Rate", "pmt");
        pv.Check("Rate", "pv");
        fv.Check("Rate", "fv");
        Span<double> v = [nper.Value, pmt.Value, pv.Value, fv.Value];
        Span<double> s = [nper.StdDev, pmt.StdDev, pv.StdDev, fv.StdDev];
        return RatePropagate(v, s, default, when);
    }

    /// <summary>Calls Rate with spans and a correlation matrix.</summary>
    /// <param name="value">The real inputs, in the order of the plain call.</param>
    /// <param name="stdDev">The standard deviations, in the same order.</param>
    /// <param name="corr">The correlation matrix, row by row, or an empty span for the identity.</param>
    /// <param name="when">The when.</param>
    /// <returns>The value, the standard deviation and the gradient of the result.</returns>
    public static unsafe MeasuredResult RatePropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr, When when = When.End)
    {
        string[] names = ["nper", "pmt", "pv", "fv"];
        CheckShape("Rate", names.Length, value, stdDev, corr);
        double[] grad = new double[names.Length];
        double outValue = 0;
        double outStdDev = 0;
        int note = 0;
        Detail d = default;
        int code;
        fixed (double* pv = value, ps = stdDev, pc = corr, pg = grad)
        {
            code = Native.RatePropagate(pv, ps, corr.IsEmpty ? null : pc, (int)when, &outValue, &outStdDev, &note, pg, &d);
        }

        return Finish("Rate", code, &d, outValue, outStdDev, note, grad, names);
    }

    /// <summary>Calls Ipmt with one measured number for each real input.</summary>
    /// <param name="rate">The rate.</param>
    /// <param name="per">The per.</param>
    /// <param name="nper">The nper.</param>
    /// <param name="pv">The pv.</param>
    /// <param name="fv">The fv.</param>
    /// <param name="when">The when.</param>
    /// <returns>The value, the standard deviation and the gradient of the result.</returns>
    public static MeasuredResult Ipmt(Measured rate, uint per, Measured nper, Measured pv, Measured fv, When when = When.End)
    {
        rate.Check("Ipmt", "rate");
        nper.Check("Ipmt", "nper");
        pv.Check("Ipmt", "pv");
        fv.Check("Ipmt", "fv");
        Span<double> v = [rate.Value, nper.Value, pv.Value, fv.Value];
        Span<double> s = [rate.StdDev, nper.StdDev, pv.StdDev, fv.StdDev];
        return IpmtPropagate(v, s, default, per, when);
    }

    /// <summary>Calls Ipmt with spans and a correlation matrix.</summary>
    /// <param name="value">The real inputs, in the order of the plain call.</param>
    /// <param name="stdDev">The standard deviations, in the same order.</param>
    /// <param name="corr">The correlation matrix, row by row, or an empty span for the identity.</param>
    /// <param name="per">The per.</param>
    /// <param name="when">The when.</param>
    /// <returns>The value, the standard deviation and the gradient of the result.</returns>
    public static unsafe MeasuredResult IpmtPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr, uint per, When when = When.End)
    {
        string[] names = ["rate", "nper", "pv", "fv"];
        CheckShape("Ipmt", names.Length, value, stdDev, corr);
        double[] grad = new double[names.Length];
        double outValue = 0;
        double outStdDev = 0;
        int note = 0;
        Detail d = default;
        int code;
        fixed (double* pv = value, ps = stdDev, pc = corr, pg = grad)
        {
            code = Native.IpmtPropagate(pv, ps, corr.IsEmpty ? null : pc, per, (int)when, &outValue, &outStdDev, &note, pg, &d);
        }

        return Finish("Ipmt", code, &d, outValue, outStdDev, note, grad, names);
    }

    /// <summary>Calls Ppmt with one measured number for each real input.</summary>
    /// <param name="rate">The rate.</param>
    /// <param name="per">The per.</param>
    /// <param name="nper">The nper.</param>
    /// <param name="pv">The pv.</param>
    /// <param name="fv">The fv.</param>
    /// <param name="when">The when.</param>
    /// <returns>The value, the standard deviation and the gradient of the result.</returns>
    public static MeasuredResult Ppmt(Measured rate, uint per, Measured nper, Measured pv, Measured fv, When when = When.End)
    {
        rate.Check("Ppmt", "rate");
        nper.Check("Ppmt", "nper");
        pv.Check("Ppmt", "pv");
        fv.Check("Ppmt", "fv");
        Span<double> v = [rate.Value, nper.Value, pv.Value, fv.Value];
        Span<double> s = [rate.StdDev, nper.StdDev, pv.StdDev, fv.StdDev];
        return PpmtPropagate(v, s, default, per, when);
    }

    /// <summary>Calls Ppmt with spans and a correlation matrix.</summary>
    /// <param name="value">The real inputs, in the order of the plain call.</param>
    /// <param name="stdDev">The standard deviations, in the same order.</param>
    /// <param name="corr">The correlation matrix, row by row, or an empty span for the identity.</param>
    /// <param name="per">The per.</param>
    /// <param name="when">The when.</param>
    /// <returns>The value, the standard deviation and the gradient of the result.</returns>
    public static unsafe MeasuredResult PpmtPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr, uint per, When when = When.End)
    {
        string[] names = ["rate", "nper", "pv", "fv"];
        CheckShape("Ppmt", names.Length, value, stdDev, corr);
        double[] grad = new double[names.Length];
        double outValue = 0;
        double outStdDev = 0;
        int note = 0;
        Detail d = default;
        int code;
        fixed (double* pv = value, ps = stdDev, pc = corr, pg = grad)
        {
            code = Native.PpmtPropagate(pv, ps, corr.IsEmpty ? null : pc, per, (int)when, &outValue, &outStdDev, &note, pg, &d);
        }

        return Finish("Ppmt", code, &d, outValue, outStdDev, note, grad, names);
    }

    /// <summary>Calls SimpleInterest with one measured number for each real input.</summary>
    /// <param name="principal">The principal.</param>
    /// <param name="rate">The rate.</param>
    /// <param name="time">The time.</param>
    /// <returns>The value, the standard deviation and the gradient of the result.</returns>
    public static MeasuredResult SimpleInterest(Measured principal, Measured rate, Measured time)
    {
        principal.Check("SimpleInterest", "principal");
        rate.Check("SimpleInterest", "rate");
        time.Check("SimpleInterest", "time");
        Span<double> v = [principal.Value, rate.Value, time.Value];
        Span<double> s = [principal.StdDev, rate.StdDev, time.StdDev];
        return SimpleInterestPropagate(v, s, default);
    }

    /// <summary>Calls SimpleInterest with spans and a correlation matrix.</summary>
    /// <param name="value">The real inputs, in the order of the plain call.</param>
    /// <param name="stdDev">The standard deviations, in the same order.</param>
    /// <param name="corr">The correlation matrix, row by row, or an empty span for the identity.</param>
    /// <returns>The value, the standard deviation and the gradient of the result.</returns>
    public static unsafe MeasuredResult SimpleInterestPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr)
    {
        string[] names = ["principal", "rate", "time"];
        CheckShape("SimpleInterest", names.Length, value, stdDev, corr);
        double[] grad = new double[names.Length];
        double outValue = 0;
        double outStdDev = 0;
        int note = 0;
        Detail d = default;
        int code;
        fixed (double* pv = value, ps = stdDev, pc = corr, pg = grad)
        {
            code = Native.SimpleInterestPropagate(pv, ps, corr.IsEmpty ? null : pc, &outValue, &outStdDev, &note, pg, &d);
        }

        return Finish("SimpleInterest", code, &d, outValue, outStdDev, note, grad, names);
    }

    /// <summary>Calls CompoundAmount with one measured number for each real input.</summary>
    /// <param name="principal">The principal.</param>
    /// <param name="annualRate">The annual rate.</param>
    /// <param name="periodsPerYear">The periods per year.</param>
    /// <param name="years">The years.</param>
    /// <returns>The value, the standard deviation and the gradient of the result.</returns>
    public static MeasuredResult CompoundAmount(Measured principal, Measured annualRate, uint periodsPerYear, Measured years)
    {
        principal.Check("CompoundAmount", "principal");
        annualRate.Check("CompoundAmount", "annual_rate");
        years.Check("CompoundAmount", "years");
        Span<double> v = [principal.Value, annualRate.Value, years.Value];
        Span<double> s = [principal.StdDev, annualRate.StdDev, years.StdDev];
        return CompoundAmountPropagate(v, s, default, periodsPerYear);
    }

    /// <summary>Calls CompoundAmount with spans and a correlation matrix.</summary>
    /// <param name="value">The real inputs, in the order of the plain call.</param>
    /// <param name="stdDev">The standard deviations, in the same order.</param>
    /// <param name="corr">The correlation matrix, row by row, or an empty span for the identity.</param>
    /// <param name="periodsPerYear">The periods per year.</param>
    /// <returns>The value, the standard deviation and the gradient of the result.</returns>
    public static unsafe MeasuredResult CompoundAmountPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr, uint periodsPerYear)
    {
        string[] names = ["principal", "annual_rate", "years"];
        CheckShape("CompoundAmount", names.Length, value, stdDev, corr);
        double[] grad = new double[names.Length];
        double outValue = 0;
        double outStdDev = 0;
        int note = 0;
        Detail d = default;
        int code;
        fixed (double* pv = value, ps = stdDev, pc = corr, pg = grad)
        {
            code = Native.CompoundAmountPropagate(pv, ps, corr.IsEmpty ? null : pc, periodsPerYear, &outValue, &outStdDev, &note, pg, &d);
        }

        return Finish("CompoundAmount", code, &d, outValue, outStdDev, note, grad, names);
    }

    /// <summary>Calls ContinuousAmount with one measured number for each real input.</summary>
    /// <param name="principal">The principal.</param>
    /// <param name="annualRate">The annual rate.</param>
    /// <param name="years">The years.</param>
    /// <returns>The value, the standard deviation and the gradient of the result.</returns>
    public static MeasuredResult ContinuousAmount(Measured principal, Measured annualRate, Measured years)
    {
        principal.Check("ContinuousAmount", "principal");
        annualRate.Check("ContinuousAmount", "annual_rate");
        years.Check("ContinuousAmount", "years");
        Span<double> v = [principal.Value, annualRate.Value, years.Value];
        Span<double> s = [principal.StdDev, annualRate.StdDev, years.StdDev];
        return ContinuousAmountPropagate(v, s, default);
    }

    /// <summary>Calls ContinuousAmount with spans and a correlation matrix.</summary>
    /// <param name="value">The real inputs, in the order of the plain call.</param>
    /// <param name="stdDev">The standard deviations, in the same order.</param>
    /// <param name="corr">The correlation matrix, row by row, or an empty span for the identity.</param>
    /// <returns>The value, the standard deviation and the gradient of the result.</returns>
    public static unsafe MeasuredResult ContinuousAmountPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr)
    {
        string[] names = ["principal", "annual_rate", "years"];
        CheckShape("ContinuousAmount", names.Length, value, stdDev, corr);
        double[] grad = new double[names.Length];
        double outValue = 0;
        double outStdDev = 0;
        int note = 0;
        Detail d = default;
        int code;
        fixed (double* pv = value, ps = stdDev, pc = corr, pg = grad)
        {
            code = Native.ContinuousAmountPropagate(pv, ps, corr.IsEmpty ? null : pc, &outValue, &outStdDev, &note, pg, &d);
        }

        return Finish("ContinuousAmount", code, &d, outValue, outStdDev, note, grad, names);
    }

    /// <summary>Calls EffectiveRate with one measured number for each real input.</summary>
    /// <param name="nominalRate">The nominal rate.</param>
    /// <param name="periodsPerYear">The periods per year.</param>
    /// <returns>The value, the standard deviation and the gradient of the result.</returns>
    public static MeasuredResult EffectiveRate(Measured nominalRate, uint periodsPerYear)
    {
        nominalRate.Check("EffectiveRate", "nominal_rate");
        Span<double> v = [nominalRate.Value];
        Span<double> s = [nominalRate.StdDev];
        return EffectiveRatePropagate(v, s, default, periodsPerYear);
    }

    /// <summary>Calls EffectiveRate with spans and a correlation matrix.</summary>
    /// <param name="value">The real inputs, in the order of the plain call.</param>
    /// <param name="stdDev">The standard deviations, in the same order.</param>
    /// <param name="corr">The correlation matrix, row by row, or an empty span for the identity.</param>
    /// <param name="periodsPerYear">The periods per year.</param>
    /// <returns>The value, the standard deviation and the gradient of the result.</returns>
    public static unsafe MeasuredResult EffectiveRatePropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr, uint periodsPerYear)
    {
        string[] names = ["nominal_rate"];
        CheckShape("EffectiveRate", names.Length, value, stdDev, corr);
        double[] grad = new double[names.Length];
        double outValue = 0;
        double outStdDev = 0;
        int note = 0;
        Detail d = default;
        int code;
        fixed (double* pv = value, ps = stdDev, pc = corr, pg = grad)
        {
            code = Native.EffectiveRatePropagate(pv, ps, corr.IsEmpty ? null : pc, periodsPerYear, &outValue, &outStdDev, &note, pg, &d);
        }

        return Finish("EffectiveRate", code, &d, outValue, outStdDev, note, grad, names);
    }

    /// <summary>Calls NominalRate with one measured number for each real input.</summary>
    /// <param name="effectiveRate">The effective rate.</param>
    /// <param name="periodsPerYear">The periods per year.</param>
    /// <returns>The value, the standard deviation and the gradient of the result.</returns>
    public static MeasuredResult NominalRate(Measured effectiveRate, uint periodsPerYear)
    {
        effectiveRate.Check("NominalRate", "effective_rate");
        Span<double> v = [effectiveRate.Value];
        Span<double> s = [effectiveRate.StdDev];
        return NominalRatePropagate(v, s, default, periodsPerYear);
    }

    /// <summary>Calls NominalRate with spans and a correlation matrix.</summary>
    /// <param name="value">The real inputs, in the order of the plain call.</param>
    /// <param name="stdDev">The standard deviations, in the same order.</param>
    /// <param name="corr">The correlation matrix, row by row, or an empty span for the identity.</param>
    /// <param name="periodsPerYear">The periods per year.</param>
    /// <returns>The value, the standard deviation and the gradient of the result.</returns>
    public static unsafe MeasuredResult NominalRatePropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr, uint periodsPerYear)
    {
        string[] names = ["effective_rate"];
        CheckShape("NominalRate", names.Length, value, stdDev, corr);
        double[] grad = new double[names.Length];
        double outValue = 0;
        double outStdDev = 0;
        int note = 0;
        Detail d = default;
        int code;
        fixed (double* pv = value, ps = stdDev, pc = corr, pg = grad)
        {
            code = Native.NominalRatePropagate(pv, ps, corr.IsEmpty ? null : pc, periodsPerYear, &outValue, &outStdDev, &note, pg, &d);
        }

        return Finish("NominalRate", code, &d, outValue, outStdDev, note, grad, names);
    }

    /// <summary>Calls TimeToMultiple with one measured number for each real input.</summary>
    /// <param name="rate">The rate.</param>
    /// <param name="multiple">The multiple.</param>
    /// <returns>The value, the standard deviation and the gradient of the result.</returns>
    public static MeasuredResult TimeToMultiple(Measured rate, Measured multiple)
    {
        rate.Check("TimeToMultiple", "rate");
        multiple.Check("TimeToMultiple", "multiple");
        Span<double> v = [rate.Value, multiple.Value];
        Span<double> s = [rate.StdDev, multiple.StdDev];
        return TimeToMultiplePropagate(v, s, default);
    }

    /// <summary>Calls TimeToMultiple with spans and a correlation matrix.</summary>
    /// <param name="value">The real inputs, in the order of the plain call.</param>
    /// <param name="stdDev">The standard deviations, in the same order.</param>
    /// <param name="corr">The correlation matrix, row by row, or an empty span for the identity.</param>
    /// <returns>The value, the standard deviation and the gradient of the result.</returns>
    public static unsafe MeasuredResult TimeToMultiplePropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr)
    {
        string[] names = ["rate", "multiple"];
        CheckShape("TimeToMultiple", names.Length, value, stdDev, corr);
        double[] grad = new double[names.Length];
        double outValue = 0;
        double outStdDev = 0;
        int note = 0;
        Detail d = default;
        int code;
        fixed (double* pv = value, ps = stdDev, pc = corr, pg = grad)
        {
            code = Native.TimeToMultiplePropagate(pv, ps, corr.IsEmpty ? null : pc, &outValue, &outStdDev, &note, pg, &d);
        }

        return Finish("TimeToMultiple", code, &d, outValue, outStdDev, note, grad, names);
    }

    /// <summary>Calls AnnuityPv with one measured number for each real input.</summary>
    /// <param name="rate">The rate.</param>
    /// <param name="nper">The nper.</param>
    /// <param name="payment">The payment.</param>
    /// <param name="when">The when.</param>
    /// <returns>The value, the standard deviation and the gradient of the result.</returns>
    public static MeasuredResult AnnuityPv(Measured rate, Measured nper, Measured payment, When when = When.End)
    {
        rate.Check("AnnuityPv", "rate");
        nper.Check("AnnuityPv", "nper");
        payment.Check("AnnuityPv", "payment");
        Span<double> v = [rate.Value, nper.Value, payment.Value];
        Span<double> s = [rate.StdDev, nper.StdDev, payment.StdDev];
        return AnnuityPvPropagate(v, s, default, when);
    }

    /// <summary>Calls AnnuityPv with spans and a correlation matrix.</summary>
    /// <param name="value">The real inputs, in the order of the plain call.</param>
    /// <param name="stdDev">The standard deviations, in the same order.</param>
    /// <param name="corr">The correlation matrix, row by row, or an empty span for the identity.</param>
    /// <param name="when">The when.</param>
    /// <returns>The value, the standard deviation and the gradient of the result.</returns>
    public static unsafe MeasuredResult AnnuityPvPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr, When when = When.End)
    {
        string[] names = ["rate", "nper", "payment"];
        CheckShape("AnnuityPv", names.Length, value, stdDev, corr);
        double[] grad = new double[names.Length];
        double outValue = 0;
        double outStdDev = 0;
        int note = 0;
        Detail d = default;
        int code;
        fixed (double* pv = value, ps = stdDev, pc = corr, pg = grad)
        {
            code = Native.AnnuityPvPropagate(pv, ps, corr.IsEmpty ? null : pc, (int)when, &outValue, &outStdDev, &note, pg, &d);
        }

        return Finish("AnnuityPv", code, &d, outValue, outStdDev, note, grad, names);
    }

    /// <summary>Calls AnnuityFv with one measured number for each real input.</summary>
    /// <param name="rate">The rate.</param>
    /// <param name="nper">The nper.</param>
    /// <param name="payment">The payment.</param>
    /// <param name="when">The when.</param>
    /// <returns>The value, the standard deviation and the gradient of the result.</returns>
    public static MeasuredResult AnnuityFv(Measured rate, Measured nper, Measured payment, When when = When.End)
    {
        rate.Check("AnnuityFv", "rate");
        nper.Check("AnnuityFv", "nper");
        payment.Check("AnnuityFv", "payment");
        Span<double> v = [rate.Value, nper.Value, payment.Value];
        Span<double> s = [rate.StdDev, nper.StdDev, payment.StdDev];
        return AnnuityFvPropagate(v, s, default, when);
    }

    /// <summary>Calls AnnuityFv with spans and a correlation matrix.</summary>
    /// <param name="value">The real inputs, in the order of the plain call.</param>
    /// <param name="stdDev">The standard deviations, in the same order.</param>
    /// <param name="corr">The correlation matrix, row by row, or an empty span for the identity.</param>
    /// <param name="when">The when.</param>
    /// <returns>The value, the standard deviation and the gradient of the result.</returns>
    public static unsafe MeasuredResult AnnuityFvPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr, When when = When.End)
    {
        string[] names = ["rate", "nper", "payment"];
        CheckShape("AnnuityFv", names.Length, value, stdDev, corr);
        double[] grad = new double[names.Length];
        double outValue = 0;
        double outStdDev = 0;
        int note = 0;
        Detail d = default;
        int code;
        fixed (double* pv = value, ps = stdDev, pc = corr, pg = grad)
        {
            code = Native.AnnuityFvPropagate(pv, ps, corr.IsEmpty ? null : pc, (int)when, &outValue, &outStdDev, &note, pg, &d);
        }

        return Finish("AnnuityFv", code, &d, outValue, outStdDev, note, grad, names);
    }

    /// <summary>Calls GrowingAnnuityPv with one measured number for each real input.</summary>
    /// <param name="rate">The rate.</param>
    /// <param name="growth">The growth.</param>
    /// <param name="nper">The nper.</param>
    /// <param name="payment">The payment.</param>
    /// <returns>The value, the standard deviation and the gradient of the result.</returns>
    public static MeasuredResult GrowingAnnuityPv(Measured rate, Measured growth, Measured nper, Measured payment)
    {
        rate.Check("GrowingAnnuityPv", "rate");
        growth.Check("GrowingAnnuityPv", "growth");
        nper.Check("GrowingAnnuityPv", "nper");
        payment.Check("GrowingAnnuityPv", "payment");
        Span<double> v = [rate.Value, growth.Value, nper.Value, payment.Value];
        Span<double> s = [rate.StdDev, growth.StdDev, nper.StdDev, payment.StdDev];
        return GrowingAnnuityPvPropagate(v, s, default);
    }

    /// <summary>Calls GrowingAnnuityPv with spans and a correlation matrix.</summary>
    /// <param name="value">The real inputs, in the order of the plain call.</param>
    /// <param name="stdDev">The standard deviations, in the same order.</param>
    /// <param name="corr">The correlation matrix, row by row, or an empty span for the identity.</param>
    /// <returns>The value, the standard deviation and the gradient of the result.</returns>
    public static unsafe MeasuredResult GrowingAnnuityPvPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr)
    {
        string[] names = ["rate", "growth", "nper", "payment"];
        CheckShape("GrowingAnnuityPv", names.Length, value, stdDev, corr);
        double[] grad = new double[names.Length];
        double outValue = 0;
        double outStdDev = 0;
        int note = 0;
        Detail d = default;
        int code;
        fixed (double* pv = value, ps = stdDev, pc = corr, pg = grad)
        {
            code = Native.GrowingAnnuityPvPropagate(pv, ps, corr.IsEmpty ? null : pc, &outValue, &outStdDev, &note, pg, &d);
        }

        return Finish("GrowingAnnuityPv", code, &d, outValue, outStdDev, note, grad, names);
    }

    /// <summary>Calls Perpetuity with one measured number for each real input.</summary>
    /// <param name="rate">The rate.</param>
    /// <param name="payment">The payment.</param>
    /// <param name="when">The when.</param>
    /// <returns>The value, the standard deviation and the gradient of the result.</returns>
    public static MeasuredResult Perpetuity(Measured rate, Measured payment, When when = When.End)
    {
        rate.Check("Perpetuity", "rate");
        payment.Check("Perpetuity", "payment");
        Span<double> v = [rate.Value, payment.Value];
        Span<double> s = [rate.StdDev, payment.StdDev];
        return PerpetuityPropagate(v, s, default, when);
    }

    /// <summary>Calls Perpetuity with spans and a correlation matrix.</summary>
    /// <param name="value">The real inputs, in the order of the plain call.</param>
    /// <param name="stdDev">The standard deviations, in the same order.</param>
    /// <param name="corr">The correlation matrix, row by row, or an empty span for the identity.</param>
    /// <param name="when">The when.</param>
    /// <returns>The value, the standard deviation and the gradient of the result.</returns>
    public static unsafe MeasuredResult PerpetuityPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr, When when = When.End)
    {
        string[] names = ["rate", "payment"];
        CheckShape("Perpetuity", names.Length, value, stdDev, corr);
        double[] grad = new double[names.Length];
        double outValue = 0;
        double outStdDev = 0;
        int note = 0;
        Detail d = default;
        int code;
        fixed (double* pv = value, ps = stdDev, pc = corr, pg = grad)
        {
            code = Native.PerpetuityPropagate(pv, ps, corr.IsEmpty ? null : pc, (int)when, &outValue, &outStdDev, &note, pg, &d);
        }

        return Finish("Perpetuity", code, &d, outValue, outStdDev, note, grad, names);
    }

    /// <summary>Calls GrowingPerpetuity with one measured number for each real input.</summary>
    /// <param name="rate">The rate.</param>
    /// <param name="growth">The growth.</param>
    /// <param name="payment">The payment.</param>
    /// <returns>The value, the standard deviation and the gradient of the result.</returns>
    public static MeasuredResult GrowingPerpetuity(Measured rate, Measured growth, Measured payment)
    {
        rate.Check("GrowingPerpetuity", "rate");
        growth.Check("GrowingPerpetuity", "growth");
        payment.Check("GrowingPerpetuity", "payment");
        Span<double> v = [rate.Value, growth.Value, payment.Value];
        Span<double> s = [rate.StdDev, growth.StdDev, payment.StdDev];
        return GrowingPerpetuityPropagate(v, s, default);
    }

    /// <summary>Calls GrowingPerpetuity with spans and a correlation matrix.</summary>
    /// <param name="value">The real inputs, in the order of the plain call.</param>
    /// <param name="stdDev">The standard deviations, in the same order.</param>
    /// <param name="corr">The correlation matrix, row by row, or an empty span for the identity.</param>
    /// <returns>The value, the standard deviation and the gradient of the result.</returns>
    public static unsafe MeasuredResult GrowingPerpetuityPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr)
    {
        string[] names = ["rate", "growth", "payment"];
        CheckShape("GrowingPerpetuity", names.Length, value, stdDev, corr);
        double[] grad = new double[names.Length];
        double outValue = 0;
        double outStdDev = 0;
        int note = 0;
        Detail d = default;
        int code;
        fixed (double* pv = value, ps = stdDev, pc = corr, pg = grad)
        {
            code = Native.GrowingPerpetuityPropagate(pv, ps, corr.IsEmpty ? null : pc, &outValue, &outStdDev, &note, pg, &d);
        }

        return Finish("GrowingPerpetuity", code, &d, outValue, outStdDev, note, grad, names);
    }

    /// <summary>Calls SinkingFundPayment with one measured number for each real input.</summary>
    /// <param name="rate">The rate.</param>
    /// <param name="nper">The nper.</param>
    /// <param name="futureValue">The future value.</param>
    /// <param name="when">The when.</param>
    /// <returns>The value, the standard deviation and the gradient of the result.</returns>
    public static MeasuredResult SinkingFundPayment(Measured rate, Measured nper, Measured futureValue, When when = When.End)
    {
        rate.Check("SinkingFundPayment", "rate");
        nper.Check("SinkingFundPayment", "nper");
        futureValue.Check("SinkingFundPayment", "future_value");
        Span<double> v = [rate.Value, nper.Value, futureValue.Value];
        Span<double> s = [rate.StdDev, nper.StdDev, futureValue.StdDev];
        return SinkingFundPaymentPropagate(v, s, default, when);
    }

    /// <summary>Calls SinkingFundPayment with spans and a correlation matrix.</summary>
    /// <param name="value">The real inputs, in the order of the plain call.</param>
    /// <param name="stdDev">The standard deviations, in the same order.</param>
    /// <param name="corr">The correlation matrix, row by row, or an empty span for the identity.</param>
    /// <param name="when">The when.</param>
    /// <returns>The value, the standard deviation and the gradient of the result.</returns>
    public static unsafe MeasuredResult SinkingFundPaymentPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr, When when = When.End)
    {
        string[] names = ["rate", "nper", "future_value"];
        CheckShape("SinkingFundPayment", names.Length, value, stdDev, corr);
        double[] grad = new double[names.Length];
        double outValue = 0;
        double outStdDev = 0;
        int note = 0;
        Detail d = default;
        int code;
        fixed (double* pv = value, ps = stdDev, pc = corr, pg = grad)
        {
            code = Native.SinkingFundPaymentPropagate(pv, ps, corr.IsEmpty ? null : pc, (int)when, &outValue, &outStdDev, &note, pg, &d);
        }

        return Finish("SinkingFundPayment", code, &d, outValue, outStdDev, note, grad, names);
    }

    /// <summary>Calls StraightLine with one measured number for each real input.</summary>
    /// <param name="cost">The cost.</param>
    /// <param name="salvage">The salvage.</param>
    /// <param name="life">The life.</param>
    /// <returns>The value, the standard deviation and the gradient of the result.</returns>
    public static MeasuredResult StraightLine(Measured cost, Measured salvage, uint life)
    {
        cost.Check("StraightLine", "cost");
        salvage.Check("StraightLine", "salvage");
        Span<double> v = [cost.Value, salvage.Value];
        Span<double> s = [cost.StdDev, salvage.StdDev];
        return StraightLinePropagate(v, s, default, life);
    }

    /// <summary>Calls StraightLine with spans and a correlation matrix.</summary>
    /// <param name="value">The real inputs, in the order of the plain call.</param>
    /// <param name="stdDev">The standard deviations, in the same order.</param>
    /// <param name="corr">The correlation matrix, row by row, or an empty span for the identity.</param>
    /// <param name="life">The life.</param>
    /// <returns>The value, the standard deviation and the gradient of the result.</returns>
    public static unsafe MeasuredResult StraightLinePropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr, uint life)
    {
        string[] names = ["cost", "salvage"];
        CheckShape("StraightLine", names.Length, value, stdDev, corr);
        double[] grad = new double[names.Length];
        double outValue = 0;
        double outStdDev = 0;
        int note = 0;
        Detail d = default;
        int code;
        fixed (double* pv = value, ps = stdDev, pc = corr, pg = grad)
        {
            code = Native.StraightLinePropagate(pv, ps, corr.IsEmpty ? null : pc, life, &outValue, &outStdDev, &note, pg, &d);
        }

        return Finish("StraightLine", code, &d, outValue, outStdDev, note, grad, names);
    }

    /// <summary>Calls DecliningBalance with one measured number for each real input.</summary>
    /// <param name="cost">The cost.</param>
    /// <param name="salvage">The salvage.</param>
    /// <param name="life">The life.</param>
    /// <param name="period">The period.</param>
    /// <returns>The value, the standard deviation and the gradient of the result.</returns>
    public static MeasuredResult DecliningBalance(Measured cost, Measured salvage, uint life, uint period)
    {
        cost.Check("DecliningBalance", "cost");
        salvage.Check("DecliningBalance", "salvage");
        Span<double> v = [cost.Value, salvage.Value];
        Span<double> s = [cost.StdDev, salvage.StdDev];
        return DecliningBalancePropagate(v, s, default, life, period);
    }

    /// <summary>Calls DecliningBalance with spans and a correlation matrix.</summary>
    /// <param name="value">The real inputs, in the order of the plain call.</param>
    /// <param name="stdDev">The standard deviations, in the same order.</param>
    /// <param name="corr">The correlation matrix, row by row, or an empty span for the identity.</param>
    /// <param name="life">The life.</param>
    /// <param name="period">The period.</param>
    /// <returns>The value, the standard deviation and the gradient of the result.</returns>
    public static unsafe MeasuredResult DecliningBalancePropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr, uint life, uint period)
    {
        string[] names = ["cost", "salvage"];
        CheckShape("DecliningBalance", names.Length, value, stdDev, corr);
        double[] grad = new double[names.Length];
        double outValue = 0;
        double outStdDev = 0;
        int note = 0;
        Detail d = default;
        int code;
        fixed (double* pv = value, ps = stdDev, pc = corr, pg = grad)
        {
            code = Native.DecliningBalancePropagate(pv, ps, corr.IsEmpty ? null : pc, life, period, &outValue, &outStdDev, &note, pg, &d);
        }

        return Finish("DecliningBalance", code, &d, outValue, outStdDev, note, grad, names);
    }

    /// <summary>Calls DoubleDecliningBalance with one measured number for each real input.</summary>
    /// <param name="cost">The cost.</param>
    /// <param name="salvage">The salvage.</param>
    /// <param name="life">The life.</param>
    /// <param name="period">The period.</param>
    /// <returns>The value, the standard deviation and the gradient of the result.</returns>
    public static MeasuredResult DoubleDecliningBalance(Measured cost, Measured salvage, uint life, uint period)
    {
        cost.Check("DoubleDecliningBalance", "cost");
        salvage.Check("DoubleDecliningBalance", "salvage");
        Span<double> v = [cost.Value, salvage.Value];
        Span<double> s = [cost.StdDev, salvage.StdDev];
        return DoubleDecliningBalancePropagate(v, s, default, life, period);
    }

    /// <summary>Calls DoubleDecliningBalance with spans and a correlation matrix.</summary>
    /// <param name="value">The real inputs, in the order of the plain call.</param>
    /// <param name="stdDev">The standard deviations, in the same order.</param>
    /// <param name="corr">The correlation matrix, row by row, or an empty span for the identity.</param>
    /// <param name="life">The life.</param>
    /// <param name="period">The period.</param>
    /// <returns>The value, the standard deviation and the gradient of the result.</returns>
    public static unsafe MeasuredResult DoubleDecliningBalancePropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr, uint life, uint period)
    {
        string[] names = ["cost", "salvage"];
        CheckShape("DoubleDecliningBalance", names.Length, value, stdDev, corr);
        double[] grad = new double[names.Length];
        double outValue = 0;
        double outStdDev = 0;
        int note = 0;
        Detail d = default;
        int code;
        fixed (double* pv = value, ps = stdDev, pc = corr, pg = grad)
        {
            code = Native.DoubleDecliningBalancePropagate(pv, ps, corr.IsEmpty ? null : pc, life, period, &outValue, &outStdDev, &note, pg, &d);
        }

        return Finish("DoubleDecliningBalance", code, &d, outValue, outStdDev, note, grad, names);
    }

    /// <summary>Calls SumOfYearsDigits with one measured number for each real input.</summary>
    /// <param name="cost">The cost.</param>
    /// <param name="salvage">The salvage.</param>
    /// <param name="life">The life.</param>
    /// <param name="period">The period.</param>
    /// <returns>The value, the standard deviation and the gradient of the result.</returns>
    public static MeasuredResult SumOfYearsDigits(Measured cost, Measured salvage, uint life, uint period)
    {
        cost.Check("SumOfYearsDigits", "cost");
        salvage.Check("SumOfYearsDigits", "salvage");
        Span<double> v = [cost.Value, salvage.Value];
        Span<double> s = [cost.StdDev, salvage.StdDev];
        return SumOfYearsDigitsPropagate(v, s, default, life, period);
    }

    /// <summary>Calls SumOfYearsDigits with spans and a correlation matrix.</summary>
    /// <param name="value">The real inputs, in the order of the plain call.</param>
    /// <param name="stdDev">The standard deviations, in the same order.</param>
    /// <param name="corr">The correlation matrix, row by row, or an empty span for the identity.</param>
    /// <param name="life">The life.</param>
    /// <param name="period">The period.</param>
    /// <returns>The value, the standard deviation and the gradient of the result.</returns>
    public static unsafe MeasuredResult SumOfYearsDigitsPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr, uint life, uint period)
    {
        string[] names = ["cost", "salvage"];
        CheckShape("SumOfYearsDigits", names.Length, value, stdDev, corr);
        double[] grad = new double[names.Length];
        double outValue = 0;
        double outStdDev = 0;
        int note = 0;
        Detail d = default;
        int code;
        fixed (double* pv = value, ps = stdDev, pc = corr, pg = grad)
        {
            code = Native.SumOfYearsDigitsPropagate(pv, ps, corr.IsEmpty ? null : pc, life, period, &outValue, &outStdDev, &note, pg, &d);
        }

        return Finish("SumOfYearsDigits", code, &d, outValue, outStdDev, note, grad, names);
    }

    /// <summary>Calls BalanceAfter with one measured number for each real input.</summary>
    /// <param name="rate">The rate.</param>
    /// <param name="nper">The nper.</param>
    /// <param name="principal">The principal.</param>
    /// <param name="k">The k.</param>
    /// <returns>The value, the standard deviation and the gradient of the result.</returns>
    public static MeasuredResult BalanceAfter(Measured rate, uint nper, Measured principal, uint k)
    {
        rate.Check("BalanceAfter", "rate");
        principal.Check("BalanceAfter", "principal");
        Span<double> v = [rate.Value, principal.Value];
        Span<double> s = [rate.StdDev, principal.StdDev];
        return BalanceAfterPropagate(v, s, default, nper, k);
    }

    /// <summary>Calls BalanceAfter with spans and a correlation matrix.</summary>
    /// <param name="value">The real inputs, in the order of the plain call.</param>
    /// <param name="stdDev">The standard deviations, in the same order.</param>
    /// <param name="corr">The correlation matrix, row by row, or an empty span for the identity.</param>
    /// <param name="nper">The nper.</param>
    /// <param name="k">The k.</param>
    /// <returns>The value, the standard deviation and the gradient of the result.</returns>
    public static unsafe MeasuredResult BalanceAfterPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr, uint nper, uint k)
    {
        string[] names = ["rate", "principal"];
        CheckShape("BalanceAfter", names.Length, value, stdDev, corr);
        double[] grad = new double[names.Length];
        double outValue = 0;
        double outStdDev = 0;
        int note = 0;
        Detail d = default;
        int code;
        fixed (double* pv = value, ps = stdDev, pc = corr, pg = grad)
        {
            code = Native.BalanceAfterPropagate(pv, ps, corr.IsEmpty ? null : pc, nper, k, &outValue, &outStdDev, &note, pg, &d);
        }

        return Finish("BalanceAfter", code, &d, outValue, outStdDev, note, grad, names);
    }

    /// <summary>Calls TotalInterest with one measured number for each real input.</summary>
    /// <param name="rate">The rate.</param>
    /// <param name="nper">The nper.</param>
    /// <param name="principal">The principal.</param>
    /// <returns>The value, the standard deviation and the gradient of the result.</returns>
    public static MeasuredResult TotalInterest(Measured rate, uint nper, Measured principal)
    {
        rate.Check("TotalInterest", "rate");
        principal.Check("TotalInterest", "principal");
        Span<double> v = [rate.Value, principal.Value];
        Span<double> s = [rate.StdDev, principal.StdDev];
        return TotalInterestPropagate(v, s, default, nper);
    }

    /// <summary>Calls TotalInterest with spans and a correlation matrix.</summary>
    /// <param name="value">The real inputs, in the order of the plain call.</param>
    /// <param name="stdDev">The standard deviations, in the same order.</param>
    /// <param name="corr">The correlation matrix, row by row, or an empty span for the identity.</param>
    /// <param name="nper">The nper.</param>
    /// <returns>The value, the standard deviation and the gradient of the result.</returns>
    public static unsafe MeasuredResult TotalInterestPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr, uint nper)
    {
        string[] names = ["rate", "principal"];
        CheckShape("TotalInterest", names.Length, value, stdDev, corr);
        double[] grad = new double[names.Length];
        double outValue = 0;
        double outStdDev = 0;
        int note = 0;
        Detail d = default;
        int code;
        fixed (double* pv = value, ps = stdDev, pc = corr, pg = grad)
        {
            code = Native.TotalInterestPropagate(pv, ps, corr.IsEmpty ? null : pc, nper, &outValue, &outStdDev, &note, pg, &d);
        }

        return Finish("TotalInterest", code, &d, outValue, outStdDev, note, grad, names);
    }

    /// <summary>Calls TotalPaid with one measured number for each real input.</summary>
    /// <param name="rate">The rate.</param>
    /// <param name="nper">The nper.</param>
    /// <param name="principal">The principal.</param>
    /// <returns>The value, the standard deviation and the gradient of the result.</returns>
    public static MeasuredResult TotalPaid(Measured rate, uint nper, Measured principal)
    {
        rate.Check("TotalPaid", "rate");
        principal.Check("TotalPaid", "principal");
        Span<double> v = [rate.Value, principal.Value];
        Span<double> s = [rate.StdDev, principal.StdDev];
        return TotalPaidPropagate(v, s, default, nper);
    }

    /// <summary>Calls TotalPaid with spans and a correlation matrix.</summary>
    /// <param name="value">The real inputs, in the order of the plain call.</param>
    /// <param name="stdDev">The standard deviations, in the same order.</param>
    /// <param name="corr">The correlation matrix, row by row, or an empty span for the identity.</param>
    /// <param name="nper">The nper.</param>
    /// <returns>The value, the standard deviation and the gradient of the result.</returns>
    public static unsafe MeasuredResult TotalPaidPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr, uint nper)
    {
        string[] names = ["rate", "principal"];
        CheckShape("TotalPaid", names.Length, value, stdDev, corr);
        double[] grad = new double[names.Length];
        double outValue = 0;
        double outStdDev = 0;
        int note = 0;
        Detail d = default;
        int code;
        fixed (double* pv = value, ps = stdDev, pc = corr, pg = grad)
        {
            code = Native.TotalPaidPropagate(pv, ps, corr.IsEmpty ? null : pc, nper, &outValue, &outStdDev, &note, pg, &d);
        }

        return Finish("TotalPaid", code, &d, outValue, outStdDev, note, grad, names);
    }
}
