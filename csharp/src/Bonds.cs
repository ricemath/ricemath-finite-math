using System.Runtime.InteropServices;

namespace RiceMath.FiniteMath;

/// <summary>A calendar date: year 1 to 9999, month 1 to 12, day.</summary>
/// <param name="Year">The year.</param>
/// <param name="Month">The month.</param>
/// <param name="Day">The day of the month.</param>
public readonly record struct Date(int Year, uint Month, uint Day);

/// <summary>A day count convention; the values are the C codes.</summary>
public enum Convention
{
    /// <summary>30/360 bond basis.</summary>
    Thirty360BondBasis = 0,

    /// <summary>30E/360.</summary>
    Thirty360European = 1,

    /// <summary>Actual/360.</summary>
    Actual360 = 2,

    /// <summary>Actual/365 fixed.</summary>
    Actual365Fixed = 3,

    /// <summary>Actual/364.</summary>
    Actual364 = 4,

    /// <summary>Actual/Actual ISDA.</summary>
    ActualActualIsda = 5,

    /// <summary>Actual/Actual ICMA; needs the next coupon date and the frequency.</summary>
    ActualActualIcma = 6,
}

/// <summary>The terms of a bond.</summary>
/// <param name="Face">The face value.</param>
/// <param name="CouponRate">The coupon rate a year.</param>
/// <param name="Frequency">The coupons a year.</param>
/// <param name="Periods">The coupons left.</param>
/// <param name="Redemption">The redemption value.</param>
/// <param name="NextCouponFraction">The part of a period to the next coupon, above 0 and at most 1.</param>
public readonly record struct Bond(double Face, double CouponRate, uint Frequency, uint Periods, double Redemption, double NextCouponFraction);

/// <summary>The terms of a bond in binary32.</summary>
/// <param name="Face">The face value.</param>
/// <param name="CouponRate">The coupon rate a year.</param>
/// <param name="Frequency">The coupons a year.</param>
/// <param name="Periods">The coupons left.</param>
/// <param name="Redemption">The redemption value.</param>
/// <param name="NextCouponFraction">The part of a period to the next coupon, above 0 and at most 1.</param>
public readonly record struct BondF32(float Face, float CouponRate, uint Frequency, uint Periods, float Redemption, float NextCouponFraction);

/// <summary>Dirty price, accrued interest and clean price.</summary>
/// <param name="Dirty">The dirty price.</param>
/// <param name="Accrued">The accrued interest.</param>
/// <param name="Clean">The clean price.</param>
public readonly record struct BondPriceResult(double Dirty, double Accrued, double Clean);

/// <summary>Dirty price, accrued interest and clean price in binary32.</summary>
/// <param name="Dirty">The dirty price.</param>
/// <param name="Accrued">The accrued interest.</param>
/// <param name="Clean">The clean price.</param>
public readonly record struct BondPriceResultF32(float Dirty, float Accrued, float Clean);

/// <summary>Duration measures of a bond.</summary>
/// <param name="Macaulay">The Macaulay duration in years.</param>
/// <param name="Modified">The modified duration.</param>
/// <param name="Convexity">The convexity.</param>
/// <param name="PriceChange1Bp">The first-order price change for a rise of one basis point.</param>
public readonly record struct BondDurationResult(double Macaulay, double Modified, double Convexity, double PriceChange1Bp);

/// <summary>Duration measures of a bond in binary32.</summary>
/// <param name="Macaulay">The Macaulay duration in years.</param>
/// <param name="Modified">The modified duration.</param>
/// <param name="Convexity">The convexity.</param>
/// <param name="PriceChange1Bp">The first-order price change for a rise of one basis point.</param>
public readonly record struct BondDurationResultF32(float Macaulay, float Modified, float Convexity, float PriceChange1Bp);

/// <summary>A day count factor: the exact fraction and its floating-point value.</summary>
/// <param name="Numerator">The numerator.</param>
/// <param name="Denominator">The denominator.</param>
/// <param name="Factor">The value.</param>
public readonly record struct DayCountFactorResult(long Numerator, long Denominator, double Factor);

/// <summary>A day count factor in binary32.</summary>
/// <param name="Numerator">The numerator.</param>
/// <param name="Denominator">The denominator.</param>
/// <param name="Factor">The value.</param>
public readonly record struct DayCountFactorResultF32(long Numerator, long Denominator, float Factor);

internal static unsafe partial class Native
{
    [LibraryImport(Library, EntryPoint = "rm_finite_bond_price")]
    internal static partial int BondPrice(double face, double couponRate, uint frequency, uint periods, double redemption, double next, double yield, double* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_bond_price_f32")]
    internal static partial int BondPriceResultF32(float face, float couponRate, uint frequency, uint periods, float redemption, float next, float yield, float* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_bond_yield")]
    internal static partial int BondYield(double dirty, double face, double couponRate, uint frequency, uint periods, double redemption, double next, double* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_bond_yield_f32")]
    internal static partial int BondYieldF32(float dirty, float face, float couponRate, uint frequency, uint periods, float redemption, float next, float* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_bond_duration")]
    internal static partial int BondDuration(double face, double couponRate, uint frequency, uint periods, double redemption, double next, double yield, double* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_bond_duration_f32")]
    internal static partial int BondDurationResultF32(float face, float couponRate, uint frequency, uint periods, float redemption, float next, float yield, float* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_zero_coupon_price")]
    internal static partial int ZeroCouponPrice(double face, double yield, uint frequency, double years, double* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_zero_coupon_price_f32")]
    internal static partial int ZeroCouponPriceF32(float face, float yield, uint frequency, float years, float* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_zero_coupon_yield")]
    internal static partial int ZeroCouponYield(double price, double face, uint frequency, double years, double* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_zero_coupon_yield_f32")]
    internal static partial int ZeroCouponYieldF32(float price, float face, uint frequency, float years, float* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_day_count_factor")]
    internal static partial int DayCountFactor(int sy, uint sm, uint sd, int ey, uint em, uint ed, int convention, int ny, uint nm, uint nd, uint frequency, double* @out, long* fraction, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_day_count_factor_f32")]
    internal static partial int DayCountFactorResultF32(int sy, uint sm, uint sd, int ey, uint em, uint ed, int convention, int ny, uint nm, uint nd, uint frequency, float* @out, long* fraction, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_days_between")]
    internal static partial int DaysBetween(int sy, uint sm, uint sd, int ey, uint em, uint ed, long* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_is_leap_year")]
    internal static partial int IsLeapYear(int year, int* @out, Detail* detail);
}

public static partial class Calc
{
    /// <summary>Calls rm_finite_bond_price.</summary>
    /// <param name="bond">The bond.</param>
    /// <param name="yieldRate">The yield a year, compounded Frequency times a year.</param>
    /// <returns>Dirty price, accrued interest and clean price.</returns>
    public static unsafe BondPriceResult BondPrice(Bond bond, double yieldRate)
    {
        double* v = stackalloc double[3];
        Detail d = default;
        int code = Native.BondPrice(bond.Face, bond.CouponRate, bond.Frequency, bond.Periods, bond.Redemption, bond.NextCouponFraction, yieldRate, v, &d);
        if (code != 0) { throw Failure("BondPrice", code, &d); }
        return new BondPriceResult(v[0], v[1], v[2]);
    }

    /// <summary>Calls rm_finite_bond_price_f32.</summary>
    /// <param name="bond">The bond.</param>
    /// <param name="yieldRate">The yield a year, compounded Frequency times a year.</param>
    /// <returns>Dirty price, accrued interest and clean price.</returns>
    public static unsafe BondPriceResultF32 BondPrice(BondF32 bond, float yieldRate)
    {
        float* v = stackalloc float[3];
        Detail d = default;
        int code = Native.BondPriceResultF32(bond.Face, bond.CouponRate, bond.Frequency, bond.Periods, bond.Redemption, bond.NextCouponFraction, yieldRate, v, &d);
        if (code != 0) { throw Failure("BondPrice", code, &d); }
        return new BondPriceResultF32(v[0], v[1], v[2]);
    }

    /// <summary>Calls rm_finite_bond_yield.</summary>
    /// <param name="dirtyPrice">The dirty price.</param>
    /// <param name="bond">The bond.</param>
    /// <returns>The yield a year.</returns>
    public static unsafe double BondYield(double dirtyPrice, Bond bond)
    {
        double value = 0;
        Detail d = default;
        int code = Native.BondYield(dirtyPrice, bond.Face, bond.CouponRate, bond.Frequency, bond.Periods, bond.Redemption, bond.NextCouponFraction, &value, &d);
        if (code != 0) { throw Failure("BondYield", code, &d); }
        return value;
    }

    /// <summary>Calls rm_finite_bond_yield_f32.</summary>
    /// <param name="dirtyPrice">The dirty price.</param>
    /// <param name="bond">The bond.</param>
    /// <returns>The yield a year.</returns>
    public static unsafe float BondYield(float dirtyPrice, BondF32 bond)
    {
        float value = 0;
        Detail d = default;
        int code = Native.BondYieldF32(dirtyPrice, bond.Face, bond.CouponRate, bond.Frequency, bond.Periods, bond.Redemption, bond.NextCouponFraction, &value, &d);
        if (code != 0) { throw Failure("BondYield", code, &d); }
        return value;
    }

    /// <summary>Calls rm_finite_bond_duration.</summary>
    /// <param name="bond">The bond.</param>
    /// <param name="yieldRate">The yield a year.</param>
    /// <returns>Macaulay and modified duration, convexity and the price change for 1 basis point.</returns>
    public static unsafe BondDurationResult BondDuration(Bond bond, double yieldRate)
    {
        double* v = stackalloc double[4];
        Detail d = default;
        int code = Native.BondDuration(bond.Face, bond.CouponRate, bond.Frequency, bond.Periods, bond.Redemption, bond.NextCouponFraction, yieldRate, v, &d);
        if (code != 0) { throw Failure("BondDuration", code, &d); }
        return new BondDurationResult(v[0], v[1], v[2], v[3]);
    }

    /// <summary>Calls rm_finite_bond_duration_f32.</summary>
    /// <param name="bond">The bond.</param>
    /// <param name="yieldRate">The yield a year.</param>
    /// <returns>Macaulay and modified duration, convexity and the price change for 1 basis point.</returns>
    public static unsafe BondDurationResultF32 BondDuration(BondF32 bond, float yieldRate)
    {
        float* v = stackalloc float[4];
        Detail d = default;
        int code = Native.BondDurationResultF32(bond.Face, bond.CouponRate, bond.Frequency, bond.Periods, bond.Redemption, bond.NextCouponFraction, yieldRate, v, &d);
        if (code != 0) { throw Failure("BondDuration", code, &d); }
        return new BondDurationResultF32(v[0], v[1], v[2], v[3]);
    }

    /// <summary>Calls rm_finite_zero_coupon_price.</summary>
    /// <param name="face">The face value.</param>
    /// <param name="yieldRate">The yield a year.</param>
    /// <param name="frequency">The compounding periods a year.</param>
    /// <param name="years">The years to maturity.</param>
    /// <returns>The price.</returns>
    public static unsafe double ZeroCouponPrice(double face, double yieldRate, uint frequency, double years)
    {
        double value = 0;
        Detail d = default;
        int code = Native.ZeroCouponPrice(face, yieldRate, frequency, years, &value, &d);
        if (code != 0) { throw Failure("ZeroCouponPrice", code, &d); }
        return value;
    }

    /// <summary>Calls rm_finite_zero_coupon_price_f32.</summary>
    /// <param name="face">The face value.</param>
    /// <param name="yieldRate">The yield a year.</param>
    /// <param name="frequency">The compounding periods a year.</param>
    /// <param name="years">The years to maturity.</param>
    /// <returns>The price.</returns>
    public static unsafe float ZeroCouponPrice(float face, float yieldRate, uint frequency, float years)
    {
        float value = 0;
        Detail d = default;
        int code = Native.ZeroCouponPriceF32(face, yieldRate, frequency, years, &value, &d);
        if (code != 0) { throw Failure("ZeroCouponPrice", code, &d); }
        return value;
    }

    /// <summary>Calls rm_finite_zero_coupon_yield.</summary>
    /// <param name="price">The price.</param>
    /// <param name="face">The face value.</param>
    /// <param name="frequency">The compounding periods a year.</param>
    /// <param name="years">The years to maturity.</param>
    /// <returns>The yield a year.</returns>
    public static unsafe double ZeroCouponYield(double price, double face, uint frequency, double years)
    {
        double value = 0;
        Detail d = default;
        int code = Native.ZeroCouponYield(price, face, frequency, years, &value, &d);
        if (code != 0) { throw Failure("ZeroCouponYield", code, &d); }
        return value;
    }

    /// <summary>Calls rm_finite_zero_coupon_yield_f32.</summary>
    /// <param name="price">The price.</param>
    /// <param name="face">The face value.</param>
    /// <param name="frequency">The compounding periods a year.</param>
    /// <param name="years">The years to maturity.</param>
    /// <returns>The yield a year.</returns>
    public static unsafe float ZeroCouponYield(float price, float face, uint frequency, float years)
    {
        float value = 0;
        Detail d = default;
        int code = Native.ZeroCouponYieldF32(price, face, frequency, years, &value, &d);
        if (code != 0) { throw Failure("ZeroCouponYield", code, &d); }
        return value;
    }

    /// <summary>Calls rm_finite_day_count_factor.</summary>
    /// <param name="start">The start date.</param>
    /// <param name="end">The end date.</param>
    /// <param name="convention">The convention.</param>
    /// <param name="nextCoupon">The next coupon date, used only by Actual/Actual ICMA.</param>
    /// <param name="frequency">The coupons a year, used only by Actual/Actual ICMA.</param>
    /// <returns>The exact fraction and its value.</returns>
    public static unsafe DayCountFactorResult DayCountFactor(Date start, Date end, Convention convention, Date nextCoupon = default, uint frequency = 0)
    {
        double value = 0;
        long* fraction = stackalloc long[2];
        Detail d = default;
        int code = Native.DayCountFactor(start.Year, start.Month, start.Day, end.Year, end.Month, end.Day, (int)convention, nextCoupon.Year, nextCoupon.Month, nextCoupon.Day, frequency, &value, fraction, &d);
        if (code != 0) { throw Failure("DayCountFactor", code, &d); }
        return new DayCountFactorResult(fraction[0], fraction[1], value);
    }

    /// <summary>Calls rm_finite_day_count_factor_f32.</summary>
    /// <param name="start">The start date.</param>
    /// <param name="end">The end date.</param>
    /// <param name="convention">The convention.</param>
    /// <param name="nextCoupon">The next coupon date, used only by Actual/Actual ICMA.</param>
    /// <param name="frequency">The coupons a year, used only by Actual/Actual ICMA.</param>
    /// <returns>The exact fraction and its value in binary32.</returns>
    public static unsafe DayCountFactorResultF32 DayCountFactorResultF32(Date start, Date end, Convention convention, Date nextCoupon = default, uint frequency = 0)
    {
        float value = 0;
        long* fraction = stackalloc long[2];
        Detail d = default;
        int code = Native.DayCountFactorResultF32(start.Year, start.Month, start.Day, end.Year, end.Month, end.Day, (int)convention, nextCoupon.Year, nextCoupon.Month, nextCoupon.Day, frequency, &value, fraction, &d);
        if (code != 0) { throw Failure("DayCountFactor", code, &d); }
        return new DayCountFactorResultF32(fraction[0], fraction[1], value);
    }

    /// <summary>Calls rm_finite_days_between.</summary>
    /// <param name="start">The start date.</param>
    /// <param name="end">The end date.</param>
    /// <returns>The days from start to end.</returns>
    public static unsafe long DaysBetween(Date start, Date end)
    {
        long value = 0;
        Detail d = default;
        int code = Native.DaysBetween(start.Year, start.Month, start.Day, end.Year, end.Month, end.Day, &value, &d);
        if (code != 0) { throw Failure("DaysBetween", code, &d); }
        return value;
    }

    /// <summary>Calls rm_finite_is_leap_year.</summary>
    /// <param name="year">The year.</param>
    /// <returns>True for a leap year.</returns>
    public static unsafe bool IsLeapYear(int year)
    {
        int value = 0;
        Detail d = default;
        int code = Native.IsLeapYear(year, &value, &d);
        if (code != 0) { throw Failure("IsLeapYear", code, &d); }
        return value != 0;
    }
}
