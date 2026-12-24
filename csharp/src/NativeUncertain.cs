using System.Runtime.InteropServices;

namespace RiceMath.FiniteMath;

internal static unsafe partial class Native
{
    [LibraryImport(Library, EntryPoint = "rm_finite_fv_propagate")]
    internal static partial int FvPropagate(double* value, double* stdDev, double* corr, int when, double* outValue, double* outStdDev, int* outNote, double* outGrad, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_pv_propagate")]
    internal static partial int PvPropagate(double* value, double* stdDev, double* corr, int when, double* outValue, double* outStdDev, int* outNote, double* outGrad, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_pmt_propagate")]
    internal static partial int PmtPropagate(double* value, double* stdDev, double* corr, int when, double* outValue, double* outStdDev, int* outNote, double* outGrad, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_nper_propagate")]
    internal static partial int NperPropagate(double* value, double* stdDev, double* corr, int when, double* outValue, double* outStdDev, int* outNote, double* outGrad, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_rate_propagate")]
    internal static partial int RatePropagate(double* value, double* stdDev, double* corr, int when, double* outValue, double* outStdDev, int* outNote, double* outGrad, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_ipmt_propagate")]
    internal static partial int IpmtPropagate(double* value, double* stdDev, double* corr, uint per, int when, double* outValue, double* outStdDev, int* outNote, double* outGrad, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_ppmt_propagate")]
    internal static partial int PpmtPropagate(double* value, double* stdDev, double* corr, uint per, int when, double* outValue, double* outStdDev, int* outNote, double* outGrad, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_simple_interest_propagate")]
    internal static partial int SimpleInterestPropagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_compound_amount_propagate")]
    internal static partial int CompoundAmountPropagate(double* value, double* stdDev, double* corr, uint periodsPerYear, double* outValue, double* outStdDev, int* outNote, double* outGrad, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_continuous_amount_propagate")]
    internal static partial int ContinuousAmountPropagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_effective_rate_propagate")]
    internal static partial int EffectiveRatePropagate(double* value, double* stdDev, double* corr, uint periodsPerYear, double* outValue, double* outStdDev, int* outNote, double* outGrad, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_nominal_rate_propagate")]
    internal static partial int NominalRatePropagate(double* value, double* stdDev, double* corr, uint periodsPerYear, double* outValue, double* outStdDev, int* outNote, double* outGrad, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_time_to_multiple_propagate")]
    internal static partial int TimeToMultiplePropagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_annuity_pv_propagate")]
    internal static partial int AnnuityPvPropagate(double* value, double* stdDev, double* corr, int when, double* outValue, double* outStdDev, int* outNote, double* outGrad, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_annuity_fv_propagate")]
    internal static partial int AnnuityFvPropagate(double* value, double* stdDev, double* corr, int when, double* outValue, double* outStdDev, int* outNote, double* outGrad, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_growing_annuity_pv_propagate")]
    internal static partial int GrowingAnnuityPvPropagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_perpetuity_propagate")]
    internal static partial int PerpetuityPropagate(double* value, double* stdDev, double* corr, int when, double* outValue, double* outStdDev, int* outNote, double* outGrad, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_growing_perpetuity_propagate")]
    internal static partial int GrowingPerpetuityPropagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_sinking_fund_payment_propagate")]
    internal static partial int SinkingFundPaymentPropagate(double* value, double* stdDev, double* corr, int when, double* outValue, double* outStdDev, int* outNote, double* outGrad, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_straight_line_propagate")]
    internal static partial int StraightLinePropagate(double* value, double* stdDev, double* corr, uint life, double* outValue, double* outStdDev, int* outNote, double* outGrad, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_declining_balance_propagate")]
    internal static partial int DecliningBalancePropagate(double* value, double* stdDev, double* corr, uint life, uint period, double* outValue, double* outStdDev, int* outNote, double* outGrad, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_double_declining_balance_propagate")]
    internal static partial int DoubleDecliningBalancePropagate(double* value, double* stdDev, double* corr, uint life, uint period, double* outValue, double* outStdDev, int* outNote, double* outGrad, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_sum_of_years_digits_propagate")]
    internal static partial int SumOfYearsDigitsPropagate(double* value, double* stdDev, double* corr, uint life, uint period, double* outValue, double* outStdDev, int* outNote, double* outGrad, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_balance_after_propagate")]
    internal static partial int BalanceAfterPropagate(double* value, double* stdDev, double* corr, uint nper, uint k, double* outValue, double* outStdDev, int* outNote, double* outGrad, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_total_interest_propagate")]
    internal static partial int TotalInterestPropagate(double* value, double* stdDev, double* corr, uint nper, double* outValue, double* outStdDev, int* outNote, double* outGrad, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_total_paid_propagate")]
    internal static partial int TotalPaidPropagate(double* value, double* stdDev, double* corr, uint nper, double* outValue, double* outStdDev, int* outNote, double* outGrad, Detail* detail);

}
