using System;
using System.Runtime.InteropServices;

namespace RiceMath.FiniteMath;

/// <summary>The error that a method throws when the library rejects an input.</summary>
public sealed class FiniteMathException : Exception
{
    internal FiniteMathException(
        string function,
        ErrorKind kind,
        string field,
        string reason,
        int position = -1,
        ulong? expected = null,
        ulong? found = null,
        ulong? index = null,
        double? expectedValue = null,
        double? foundValue = null)
        : base(function + ": " + kind + (field.Length > 0 ? " (" + field + ")" : string.Empty) + (reason.Length > 0 ? ": " + reason : string.Empty))
    {
        Function = function;
        Kind = kind;
        Field = field;
        Reason = reason;
        Position = position;
        Expected = expected;
        Found = found;
        Index = index;
        ExpectedValue = expectedValue;
        FoundValue = foundValue;
    }

    /// <summary>Gets the kind of the error.</summary>
    public ErrorKind Kind { get; }

    /// <summary>Gets the name of the input that the library names, or an empty text.</summary>
    public string Field { get; }

    /// <summary>Gets a short text that says why the input was rejected.</summary>
    public string Reason { get; }

    /// <summary>Gets the 0-based place of the argument in the C call, or -1.</summary>
    public int Position { get; }

    /// <summary>Gets the expected count, when the library sets it.</summary>
    public ulong? Expected { get; }

    /// <summary>Gets the count that was found, when the library sets it.</summary>
    public ulong? Found { get; }

    /// <summary>Gets the index of the fault, when the library sets it.</summary>
    public ulong? Index { get; }

    /// <summary>Gets the expected value, when the library sets it.</summary>
    public double? ExpectedValue { get; }

    /// <summary>Gets the value that was found, when the library sets it.</summary>
    public double? FoundValue { get; }

    /// <summary>Gets the name of the method that failed.</summary>
    public string Function { get; }

    internal static unsafe FiniteMathException From(string function, int code, Detail* d)
    {
        int kindNumber = code & 255;
        ErrorKind kind = (kindNumber >= 1 && kindNumber <= 8) || kindNumber == 16 ? (ErrorKind)kindNumber : ErrorKind.UnknownError;
        int position = code >= 256 ? (code >> 8) - 1 : -1;
        string field = Marshal.PtrToStringUTF8((IntPtr)d->Field) ?? string.Empty;
        string reason = Marshal.PtrToStringUTF8((IntPtr)d->Reason) ?? string.Empty;
        uint set = d->Set;
        return new FiniteMathException(
            function,
            kind,
            field,
            reason,
            position,
            (set & 1) != 0 ? d->Expected : null,
            (set & 2) != 0 ? d->Found : null,
            (set & 4) != 0 ? d->Index : null,
            (set & 8) != 0 ? d->ExpectedValue : null,
            (set & 16) != 0 ? d->FoundValue : null);
    }
}
