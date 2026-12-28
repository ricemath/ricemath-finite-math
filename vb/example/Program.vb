Imports System
Imports System.Globalization
Imports RiceMath.FiniteMath

Module Example
    Sub Main()
        Dim c As CultureInfo = CultureInfo.InvariantCulture

        ' A loan of 200000 at 6 % a year, paid every month for 30 years.
        Dim payment As Double = Calc.Pmt(0.06 / 12, 360.0, 200000.0, 0.0, [When].End)
        Console.WriteLine("Monthly payment: " & payment.ToString("F2", c))

        Dim table As Period() = Calc.Schedule(0.06 / 12, 360UI, 200000.0)
        Dim first As Period = table(0)
        Console.WriteLine("Payment 1: interest " & first.Interest.ToString("F2", c) & ", principal " & first.Principal.ToString("F2", c) & ", balance " & first.Balance.ToString("F2", c))

        ' The rate is known to +/- 0.0005 a month.
        Dim measured As MeasuredResult = Calc.Pmt(New Measured(0.06 / 12, 0.0005), Measured.Exact(360.0), Measured.Exact(200000.0), Measured.Exact(0.0), [When].End)
        Console.WriteLine("With a standard deviation: " & measured.Value.ToString("F2", c) & " +/- " & measured.StdDev.ToString("F2", c))

        Try
            Calc.Pmt(-1.0, 360.0, 200000.0, 0.0, [When].End)
        Catch e As FiniteMathException
            Console.WriteLine("Error kind: " & e.Kind.ToString())
            Console.WriteLine("Input: " & e.Field)
            Console.WriteLine("Reason: " & e.Reason)
        End Try
    End Sub
End Module
