using System.Runtime.InteropServices;

namespace RiceMath.FiniteMath;

internal static unsafe partial class Native
{
    [LibraryImport(Library, EntryPoint = "rm_finite_npv_dated")]
    internal static unsafe partial int NpvDated(double rate, double* amounts, double* times, nuint count, double* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_irr_dated")]
    internal static unsafe partial int IrrDated(double* amounts, double* times, nuint count, double* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_xnpv")]
    internal static unsafe partial int Xnpv(double rate, double* amounts, long* dayNumbers, nuint count, double* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_xnpv_with")]
    internal static unsafe partial int XnpvWith(double rate, double* amounts, long* dayNumbers, nuint count, double yearDays, double* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_xirr")]
    internal static unsafe partial int Xirr(double* amounts, long* dayNumbers, nuint count, double guess, double* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_xirr_all")]
    internal static unsafe partial int XirrAll(double* amounts, long* dayNumbers, nuint count, double low, double high, double* @out, nuint outLen, nuint* found, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_xnpv_u")]
    internal static unsafe partial int XnpvU(double rate, double rateStdDev, double* amounts, double* amountStdDevs, long* dayNumbers, nuint count, double* outValue, double* outStdDev, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_xirr_u")]
    internal static unsafe partial int XirrU(double* amounts, double* amountStdDevs, long* dayNumbers, nuint count, double guess, double* outValue, double* outStdDev, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_npv_dated_f32")]
    internal static unsafe partial int NpvDatedF32(float rate, float* amounts, float* times, nuint count, float* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_irr_dated_f32")]
    internal static unsafe partial int IrrDatedF32(float* amounts, float* times, nuint count, float* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_xnpv_f32")]
    internal static unsafe partial int XnpvF32(float rate, float* amounts, long* dayNumbers, nuint count, float* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_xnpv_with_f32")]
    internal static unsafe partial int XnpvWithF32(float rate, float* amounts, long* dayNumbers, nuint count, float yearDays, float* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_xirr_f32")]
    internal static unsafe partial int XirrF32(float* amounts, long* dayNumbers, nuint count, float guess, float* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_xirr_all_f32")]
    internal static unsafe partial int XirrAllF32(float* amounts, long* dayNumbers, nuint count, float low, float high, float* @out, nuint outLen, nuint* found, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_xnpv_u_f32")]
    internal static unsafe partial int XnpvUF32(float rate, float rateStdDev, float* amounts, float* amountStdDevs, long* dayNumbers, nuint count, float* outValue, float* outStdDev, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_xirr_u_f32")]
    internal static unsafe partial int XirrUF32(float* amounts, float* amountStdDevs, long* dayNumbers, nuint count, float guess, float* outValue, float* outStdDev, Detail* detail);

}
