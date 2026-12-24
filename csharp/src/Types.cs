namespace RiceMath.FiniteMath;

/// <summary>When in a period a payment falls.</summary>
public enum When
{
    /// <summary>The payment is at the end of the period.</summary>
    End = 0,

    /// <summary>The payment is at the start of the period.</summary>
    Begin = 1,
}

/// <summary>The kind of an error that the library reports.</summary>
public enum ErrorKind
{
    /// <summary>An input is not valid.</summary>
    InvalidInput = 1,

    /// <summary>An array has the wrong length.</summary>
    LengthMismatch = 2,

    /// <summary>The matrix is singular.</summary>
    Singular = 3,

    /// <summary>The result has no finite value.</summary>
    NoValue = 4,

    /// <summary>No solution was found.</summary>
    NoSolution = 5,

    /// <summary>A pointer was null.</summary>
    NullPointer = 6,

    /// <summary>The core library stopped on an internal fault.</summary>
    Panic = 7,

    /// <summary>The library gave an error that this package does not know.</summary>
    UnknownError = 8,

    /// <summary>A standard deviation is negative, infinite or not a number.</summary>
    InvalidStdDev = 16,
}

/// <summary>One row of a loan table, in double precision.</summary>
/// <param name="Number">The number of the period, from 1.</param>
/// <param name="Payment">The payment of the period.</param>
/// <param name="Interest">The interest part of the payment.</param>
/// <param name="Principal">The principal part of the payment.</param>
/// <param name="Balance">The balance after the payment.</param>
public readonly record struct Period(uint Number, double Payment, double Interest, double Principal, double Balance);

/// <summary>One row of a loan table, in single precision.</summary>
/// <param name="Number">The number of the period, from 1.</param>
/// <param name="Payment">The payment of the period.</param>
/// <param name="Interest">The interest part of the payment.</param>
/// <param name="Principal">The principal part of the payment.</param>
/// <param name="Balance">The balance after the payment.</param>
public readonly record struct PeriodF32(uint Number, float Payment, float Interest, float Principal, float Balance);
