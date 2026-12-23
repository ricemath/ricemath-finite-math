using System.Runtime.InteropServices;

namespace RiceMath.FiniteMath;

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct Detail
{
    public int Code;
    public uint Set;
    public ulong Expected;
    public ulong Found;
    public ulong Index;
    public double ExpectedValue;
    public double FoundValue;
    public fixed byte Field[32];
    public fixed byte Reason[128];
}

[StructLayout(LayoutKind.Sequential)]
internal struct NativePeriod
{
    public uint Number;
    public double Payment;
    public double Interest;
    public double Principal;
    public double Balance;
}

[StructLayout(LayoutKind.Sequential)]
internal struct NativePeriodF32
{
    public uint Number;
    public float Payment;
    public float Interest;
    public float Principal;
    public float Balance;
}

internal static unsafe partial class Native
{
    internal const string Library = "ricemath_finite_math_capi";

    static Native()
    {
        Loader.Install();
    }

    [LibraryImport(Library, EntryPoint = "rm_finite_version")]
    internal static partial byte* RmFiniteVersion();

    [LibraryImport(Library, EntryPoint = "rm_finite_fv")]
    internal static unsafe partial int Fv(double rate, double nper, double pmt, double pv, int when, double* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_fv_f32")]
    internal static unsafe partial int FvF32(float rate, float nper, float pmt, float pv, int when, float* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_pv")]
    internal static unsafe partial int Pv(double rate, double nper, double pmt, double fv, int when, double* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_pv_f32")]
    internal static unsafe partial int PvF32(float rate, float nper, float pmt, float fv, int when, float* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_pmt")]
    internal static unsafe partial int Pmt(double rate, double nper, double pv, double fv, int when, double* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_pmt_f32")]
    internal static unsafe partial int PmtF32(float rate, float nper, float pv, float fv, int when, float* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_nper")]
    internal static unsafe partial int Nper(double rate, double pmt, double pv, double fv, int when, double* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_nper_f32")]
    internal static unsafe partial int NperF32(float rate, float pmt, float pv, float fv, int when, float* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_rate")]
    internal static unsafe partial int Rate(double nper, double pmt, double pv, double fv, int when, double* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_rate_f32")]
    internal static unsafe partial int RateF32(float nper, float pmt, float pv, float fv, int when, float* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_ipmt")]
    internal static unsafe partial int Ipmt(double rate, uint per, double nper, double pv, double fv, int when, double* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_ipmt_f32")]
    internal static unsafe partial int IpmtF32(float rate, uint per, float nper, float pv, float fv, int when, float* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_ppmt")]
    internal static unsafe partial int Ppmt(double rate, uint per, double nper, double pv, double fv, int when, double* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_ppmt_f32")]
    internal static unsafe partial int PpmtF32(float rate, uint per, float nper, float pv, float fv, int when, float* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_simple_interest")]
    internal static unsafe partial int SimpleInterest(double principal, double rate, double time, double* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_simple_interest_f32")]
    internal static unsafe partial int SimpleInterestF32(float principal, float rate, float time, float* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_compound_amount")]
    internal static unsafe partial int CompoundAmount(double principal, double annualRate, uint periodsPerYear, double years, double* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_compound_amount_f32")]
    internal static unsafe partial int CompoundAmountF32(float principal, float annualRate, uint periodsPerYear, float years, float* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_continuous_amount")]
    internal static unsafe partial int ContinuousAmount(double principal, double annualRate, double years, double* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_continuous_amount_f32")]
    internal static unsafe partial int ContinuousAmountF32(float principal, float annualRate, float years, float* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_effective_rate")]
    internal static unsafe partial int EffectiveRate(double nominalRate, uint periodsPerYear, double* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_effective_rate_f32")]
    internal static unsafe partial int EffectiveRateF32(float nominalRate, uint periodsPerYear, float* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_nominal_rate")]
    internal static unsafe partial int NominalRate(double effectiveRate, uint periodsPerYear, double* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_nominal_rate_f32")]
    internal static unsafe partial int NominalRateF32(float effectiveRate, uint periodsPerYear, float* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_time_to_multiple")]
    internal static unsafe partial int TimeToMultiple(double rate, double multiple, double* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_time_to_multiple_f32")]
    internal static unsafe partial int TimeToMultipleF32(float rate, float multiple, float* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_annuity_pv")]
    internal static unsafe partial int AnnuityPv(double rate, double nper, double payment, int when, double* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_annuity_pv_f32")]
    internal static unsafe partial int AnnuityPvF32(float rate, float nper, float payment, int when, float* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_annuity_fv")]
    internal static unsafe partial int AnnuityFv(double rate, double nper, double payment, int when, double* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_annuity_fv_f32")]
    internal static unsafe partial int AnnuityFvF32(float rate, float nper, float payment, int when, float* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_growing_annuity_pv")]
    internal static unsafe partial int GrowingAnnuityPv(double rate, double growth, double nper, double payment, double* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_growing_annuity_pv_f32")]
    internal static unsafe partial int GrowingAnnuityPvF32(float rate, float growth, float nper, float payment, float* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_perpetuity")]
    internal static unsafe partial int Perpetuity(double rate, double payment, int when, double* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_perpetuity_f32")]
    internal static unsafe partial int PerpetuityF32(float rate, float payment, int when, float* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_growing_perpetuity")]
    internal static unsafe partial int GrowingPerpetuity(double rate, double growth, double payment, double* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_growing_perpetuity_f32")]
    internal static unsafe partial int GrowingPerpetuityF32(float rate, float growth, float payment, float* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_sinking_fund_payment")]
    internal static unsafe partial int SinkingFundPayment(double rate, double nper, double futureValue, int when, double* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_sinking_fund_payment_f32")]
    internal static unsafe partial int SinkingFundPaymentF32(float rate, float nper, float futureValue, int when, float* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_straight_line")]
    internal static unsafe partial int StraightLine(double cost, double salvage, uint life, double* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_straight_line_f32")]
    internal static unsafe partial int StraightLineF32(float cost, float salvage, uint life, float* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_declining_balance")]
    internal static unsafe partial int DecliningBalance(double cost, double salvage, uint life, uint period, double* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_declining_balance_f32")]
    internal static unsafe partial int DecliningBalanceF32(float cost, float salvage, uint life, uint period, float* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_double_declining_balance")]
    internal static unsafe partial int DoubleDecliningBalance(double cost, double salvage, uint life, uint period, double* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_double_declining_balance_f32")]
    internal static unsafe partial int DoubleDecliningBalanceF32(float cost, float salvage, uint life, uint period, float* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_sum_of_years_digits")]
    internal static unsafe partial int SumOfYearsDigits(double cost, double salvage, uint life, uint period, double* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_sum_of_years_digits_f32")]
    internal static unsafe partial int SumOfYearsDigitsF32(float cost, float salvage, uint life, uint period, float* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_balance_after")]
    internal static unsafe partial int BalanceAfter(double rate, uint nper, double principal, uint k, double* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_balance_after_f32")]
    internal static unsafe partial int BalanceAfterF32(float rate, uint nper, float principal, uint k, float* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_total_interest")]
    internal static unsafe partial int TotalInterest(double rate, uint nper, double principal, double* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_total_interest_f32")]
    internal static unsafe partial int TotalInterestF32(float rate, uint nper, float principal, float* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_total_paid")]
    internal static unsafe partial int TotalPaid(double rate, uint nper, double principal, double* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_total_paid_f32")]
    internal static unsafe partial int TotalPaidF32(float rate, uint nper, float principal, float* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_npv")]
    internal static unsafe partial int Npv(double rate, double* values, nuint count, double* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_npv_f32")]
    internal static unsafe partial int NpvF32(float rate, float* values, nuint count, float* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_irr")]
    internal static unsafe partial int Irr(double* values, nuint count, double* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_irr_f32")]
    internal static unsafe partial int IrrF32(float* values, nuint count, float* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_mirr")]
    internal static unsafe partial int Mirr(double* values, nuint count, double financeRate, double reinvestRate, double* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_mirr_f32")]
    internal static unsafe partial int MirrF32(float* values, nuint count, float financeRate, float reinvestRate, float* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_add")]
    internal static unsafe partial int Add(nuint rows, nuint cols, double* a, double* b, double* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_add_f32")]
    internal static unsafe partial int AddF32(nuint rows, nuint cols, float* a, float* b, float* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_multiply")]
    internal static unsafe partial int Multiply(nuint m, nuint k, nuint p, double* a, double* b, double* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_multiply_f32")]
    internal static unsafe partial int MultiplyF32(nuint m, nuint k, nuint p, float* a, float* b, float* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_power")]
    internal static unsafe partial int Power(nuint n, double* a, uint e, double* @out, double* work, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_power_f32")]
    internal static unsafe partial int PowerF32(nuint n, float* a, uint e, float* @out, float* work, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_determinant")]
    internal static unsafe partial int Determinant(nuint n, double* a, double* work, double* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_determinant_f32")]
    internal static unsafe partial int DeterminantF32(nuint n, float* a, float* work, float* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_solve")]
    internal static unsafe partial int Solve(nuint n, double* a, double* b, double* x, double* work, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_solve_f32")]
    internal static unsafe partial int SolveF32(nuint n, float* a, float* b, float* x, float* work, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_inverse")]
    internal static unsafe partial int Inverse(nuint n, double* a, double* @out, double* work, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_inverse_f32")]
    internal static unsafe partial int InverseF32(nuint n, float* a, float* @out, float* work, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_is_row_stochastic")]
    internal static unsafe partial int IsRowStochastic(nuint n, double* p, double tol, int* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_is_row_stochastic_f32")]
    internal static unsafe partial int IsRowStochasticF32(nuint n, float* p, float tol, int* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_distribution_after")]
    internal static unsafe partial int DistributionAfter(nuint n, double* p, double* start, uint steps, double* @out, double* work, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_distribution_after_f32")]
    internal static unsafe partial int DistributionAfterF32(nuint n, float* p, float* start, uint steps, float* @out, float* work, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_stationary_distribution")]
    internal static unsafe partial int StationaryDistribution(nuint n, double* p, double* @out, double* work, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_stationary_distribution_f32")]
    internal static unsafe partial int StationaryDistributionF32(nuint n, float* p, float* @out, float* work, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_fundamental_matrix")]
    internal static unsafe partial int FundamentalMatrix(nuint t, double* q, double* @out, double* work, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_fundamental_matrix_f32")]
    internal static unsafe partial int FundamentalMatrixF32(nuint t, float* q, float* @out, float* work, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_expected_steps")]
    internal static unsafe partial int ExpectedSteps(nuint t, double* q, double* @out, double* work, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_expected_steps_f32")]
    internal static unsafe partial int ExpectedStepsF32(nuint t, float* q, float* @out, float* work, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_absorption_probabilities")]
    internal static unsafe partial int AbsorptionProbabilities(nuint t, nuint a, double* q, double* r, double* @out, double* work, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_absorption_probabilities_f32")]
    internal static unsafe partial int AbsorptionProbabilitiesF32(nuint t, nuint a, float* q, float* r, float* @out, float* work, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_schedule")]
    internal static unsafe partial int Schedule(double rate, uint nper, double principal, NativePeriod* @out, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_finite_schedule_f32")]
    internal static unsafe partial int ScheduleF32(float rate, uint nper, float principal, NativePeriodF32* @out, Detail* detail);
}
