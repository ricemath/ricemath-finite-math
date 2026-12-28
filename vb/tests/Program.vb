Imports System
Imports System.Collections.Generic
Imports System.Globalization
Imports System.IO
Imports System.Text.RegularExpressions
Imports RiceMath.FiniteMath

' A plain program, no test package. It calls the C# assembly from Visual Basic, one function for
' each form of the class Calc, and it returns a code that is not 0 when a check fails.
Module Tests
    Private ReadOnly Failures As New List(Of String)()

    Function Main(args As String()) As Integer
        Dim root As String = FindRoot()
        If String.IsNullOrEmpty(Environment.GetEnvironmentVariable("RICEMATH_FINITE_MATH_LIB")) Then
            Environment.SetEnvironmentVariable("RICEMATH_FINITE_MATH_LIB", Path.Combine(root, "target", "release", "libricemath_finite_math_capi.so"))
        End If

        Dim names As String() = {"numbers", "single", "array", "structure", "measured", "rejected input", "page names", "page example"}
        Dim checks As Action(Of String)() = {AddressOf Numbers, AddressOf SingleForm, AddressOf ArrayForm, AddressOf StructureForm, AddressOf MeasuredForm, AddressOf RejectedInput, AddressOf PageNames, AddressOf PageExample}
        For i As Integer = 0 To names.Length - 1
            Dim before As Integer = Failures.Count
            Try
                checks(i)(root)
            Catch e As Exception
                Failures.Add(names(i) & ": " & e.ToString())
            End Try
            Console.WriteLine(names(i) & If(Failures.Count = before, ": ok", ": FAILED"))
        Next

        If Failures.Count > 0 Then
            For Each f As String In Failures
                Console.WriteLine(f)
            Next
            Console.WriteLine(Failures.Count & " failures")
            Return 1
        End If
        Console.WriteLine("all tests ok")
        Return 0
    End Function

    Private Sub Expect(ok As Boolean, message As String)
        If Not ok Then Failures.Add(message)
    End Sub

    Private Function FindRoot() As String
        Dim dir As String = AppContext.BaseDirectory
        While dir IsNot Nothing
            If File.Exists(Path.Combine(dir, "capi", "include", "ricemath_finite_math.h")) Then Return dir
            dir = Path.GetDirectoryName(dir)
        End While
        Throw New InvalidOperationException("repository root not found")
    End Function

    Private Function Number(text As String) As Double
        Select Case text.ToLowerInvariant()
            Case "nan" : Return Double.NaN
            Case "inf", "+inf", "infinity" : Return Double.PositiveInfinity
            Case "-inf", "-infinity" : Return Double.NegativeInfinity
            Case Else : Return Double.Parse(text, CultureInfo.InvariantCulture)
        End Select
    End Function

    Private Function ParseList(text As String) As Double()
        If text = "-" Then Return New Double() {}
        Dim parts As String() = text.Split(","c)
        Dim result(parts.Length - 1) As Double
        For i As Integer = 0 To parts.Length - 1
            result(i) = Number(parts(i))
        Next
        Return result
    End Function

    Private Function Slice(a As Double(), start As Integer) As Double()
        Dim result(a.Length - start - 1) As Double
        Array.Copy(a, start, result, 0, result.Length)
        Return result
    End Function

    Private Function ToSingles(a As Double()) As Single()
        Dim result(a.Length - 1) As Single
        For i As Integer = 0 To a.Length - 1
            result(i) = CSng(a(i))
        Next
        Return result
    End Function

    ' The rows of a fixture file for one function: the file has the columns
    ' function, case, when, inputs, result, scale and k (the tolerance factor).
    Private Function Rows(root As String, fileName As String, name As String) As List(Of String())
        Dim result As New List(Of String())()
        For Each line As String In File.ReadLines(Path.Combine(root, "tests", "fixtures", fileName))
            If line.StartsWith("#", StringComparison.Ordinal) OrElse line.Trim().Length = 0 Then Continue For
            Dim f As String() = line.Split(vbTab(0))
            If f(0) = name Then result.Add(f)
        Next
        Return result
    End Function

    Private Function WhenOf(text As String) As [When]
        Return If(text = "begin", [When].Begin, [When].End)
    End Function

    ' The tolerance of the C# test: k * eps * scale.
    Private Sub Compare(id As String, got As Double(), f As String(), eps As Double)
        Dim want As Double() = ParseList(f(4))
        Dim scale As Double() = ParseList(f(5))
        Dim k As Double = Number(f(6))
        Expect(got.Length = want.Length, id & ": length " & got.Length & " differs from " & want.Length)
        If got.Length <> want.Length Then Return
        For i As Integer = 0 To want.Length - 1
            Dim s As Double = If(scale.Length = 1, scale(0), scale(i))
            Expect(Math.Abs(got(i) - want(i)) <= k * eps * s, id & " element " & i & ": got " & got(i) & ", fixture " & want(i))
        Next
    End Sub

    Private Function Values(f As String()) As Boolean
        Return Not f(4).StartsWith("err:", StringComparison.Ordinal)
    End Function

    ' Form: numbers only.
    Private Sub Numbers(root As String)
        Dim n As Integer = 0
        For Each f As String() In Rows(root, "finite.tsv", "pmt")
            If Not Values(f) Then Continue For
            Dim a As Double() = ParseList(f(3))
            Compare("pmt case " & f(1), {Calc.Pmt(a(0), a(1), a(2), a(3), WhenOf(f(2)))}, f, Math.Pow(2, -52))
            n += 1
        Next
        Expect(n > 0, "no pmt row was replayed")
    End Sub

    ' Form: Single.
    Private Sub SingleForm(root As String)
        Dim n As Integer = 0
        For Each f As String() In Rows(root, "finite_f32.tsv", "pmt")
            If Not Values(f) Then Continue For
            Dim a As Double() = ParseList(f(3))
            Dim y As Single = Calc.Pmt(CSng(a(0)), CSng(a(1)), CSng(a(2)), CSng(a(3)), WhenOf(f(2)))
            Compare("pmt f32 case " & f(1), {CDbl(y)}, f, Math.Pow(2, -23))
            n += 1
        Next
        Expect(n > 0, "no single precision pmt row was replayed")
    End Sub

    ' Form: array input.
    Private Sub ArrayForm(root As String)
        Dim n As Integer = 0
        For Each f As String() In Rows(root, "finite.tsv", "npv")
            If Not Values(f) Then Continue For
            Dim a As Double() = ParseList(f(3))
            Compare("npv case " & f(1), {Calc.Npv(a(0), Slice(a, 1))}, f, Math.Pow(2, -52))
            n += 1
        Next
        Expect(n > 0, "no npv row was replayed")
        ' Form: array result.
        Dim m As Integer = 0
        For Each f As String() In Rows(root, "finite.tsv", "add")
            If Not Values(f) Then Continue For
            Dim a As Double() = ParseList(f(3))
            Dim rowCount As Integer = CInt(a(0))
            Dim colCount As Integer = CInt(a(1))
            Dim size As Integer = rowCount * colCount
            Dim left(size - 1) As Double
            Dim right(size - 1) As Double
            Array.Copy(a, 2, left, 0, size)
            Array.Copy(a, 2 + size, right, 0, size)
            Compare("add case " & f(1), Calc.Add(rowCount, colCount, left, right), f, Math.Pow(2, -52))
            m += 1
        Next
        Expect(m > 0, "no add row was replayed")
    End Sub

    ' Form: structure (a row of a loan table).
    Private Sub StructureForm(root As String)
        Dim n As Integer = 0
        For Each f As String() In Rows(root, "finite.tsv", "schedule")
            If Not Values(f) Then Continue For
            Dim a As Double() = ParseList(f(3))
            Dim table As Period() = Calc.Schedule(a(0), CUInt(a(1)), a(2))
            Dim r As Period = table(CInt(a(3)) - 1)
            Compare("schedule case " & f(1), {r.Payment, r.Interest, r.Principal, r.Balance}, f, Math.Pow(2, -52))
            n += 1
        Next
        Expect(n > 0, "no schedule row was replayed")
    End Sub

    Private Function Close(got As Double, want As Double) As Boolean
        Return Math.Abs(got - want) <= 1.0E-9 * Math.Abs(want) + 1.0E-12
    End Function

    ' Form: measured number with a standard deviation (the tolerance of the C# test).
    Private Sub MeasuredForm(root As String)
        Dim n As Integer = 0
        For Each line As String In File.ReadLines(Path.Combine(root, "tests", "data", "uncertain_reference.tsv"))
            If line.Length = 0 OrElse line(0) = "#"c Then Continue For
            Dim c As String() = line.Split(vbTab(0))
            If c(0) <> "simple_interest" Then Continue For
            Dim x As Double() = ParseList(c(2))
            Dim sd As Double() = ParseList(c(3))
            Dim grad As Double() = ParseList(c(4))
            Dim r As MeasuredResult = Calc.SimpleInterest(New Measured(x(0), sd(0)), New Measured(x(1), sd(1)), New Measured(x(2), sd(2)))
            Expect(Close(r.StdDev, Number(c(5))), "simple_interest std dev " & r.StdDev & " differs from " & c(5))
            For i As Integer = 0 To grad.Length - 1
                Expect(Close(r.Gradient(i), grad(i)), "simple_interest gradient " & i & " differs")
            Next
            n += 1
        Next
        Expect(n > 0, "no simple_interest reference row was replayed")
        ' A bad standard deviation is an error with the kind and the field.
        Try
            Calc.SimpleInterest(New Measured(1.0, -1.0), Measured.Exact(0.05), Measured.Exact(2.0))
            Expect(False, "a negative standard deviation was accepted")
        Catch e As FiniteMathException
            Expect(e.Kind = ErrorKind.InvalidStdDev AndAlso e.Field = "std_dev", "std dev error: " & e.Message)
        End Try
    End Sub

    ' Form: a rejected input. The exception has the kind and the field.
    Private Sub RejectedInput(root As String)
        Dim n As Integer = 0
        For Each f As String() In Rows(root, "finite.tsv", "pmt")
            If Values(f) Then Continue For
            Dim tag As String() = f(4).Split(":"c)
            Dim a As Double() = ParseList(f(3))
            Try
                Calc.Pmt(a(0), a(1), a(2), a(3), WhenOf(f(2)))
                Expect(False, "pmt case " & f(1) & ": expected an error")
            Catch e As FiniteMathException
                Expect(e.Kind.ToString() = tag(1), "pmt case " & f(1) & ": kind " & e.Kind.ToString() & " instead of " & tag(1))
                Expect(e.Field = tag(2), "pmt case " & f(1) & ": field " & e.Field & " instead of " & tag(2))
                n += 1
            End Try
        Next
        Expect(n > 0, "no rejected pmt row was replayed")
        Try
            Calc.Pmt(-1.0, 360.0, 200000.0, 0.0, [When].End)
            Expect(False, "a rate of -1 was accepted")
        Catch e As FiniteMathException
            Expect(e.Kind = ErrorKind.InvalidInput AndAlso e.Field = "rate" AndAlso e.Reason.Length > 0, "rate error: " & e.Message)
        End Try
        Expect(Math.Abs(Calc.Pmt(0.005, 360.0, 200000.0, 0.0, [When].End) + 1199.10105) < 0.00001, "the program does not go on after an error")
    End Sub

    ' Each function name on the page is a member of the class Calc.
    Private Sub PageNames(root As String)
        Dim page As String = File.ReadAllText(Path.Combine(root, "vb", "README.md"))
        Dim found As Integer = 0
        For Each m As Match In Regex.Matches(page, "\bCalc\.([A-Z][A-Za-z0-9]*)\(")
            found += 1
            Expect(GetType(Calc).GetMember(m.Groups(1).Value).Length > 0, "the page names Calc." & m.Groups(1).Value & ", the assembly has no such member")
        Next
        Expect(found >= 42, "the page names only " & found & " calls")
    End Sub

    ' The example of the page is the file vb/example/Program.vb.
    Private Sub PageExample(root As String)
        Dim page As String = File.ReadAllText(Path.Combine(root, "vb", "README.md")).Replace(vbCr, "")
        Dim section As String = page.Split(New String() {"## A complete example"}, StringSplitOptions.None)(1)
        Dim m As Match = Regex.Match(section, "```vb\n(.*?)\n```", RegexOptions.Singleline)
        Expect(m.Success, "the page has no Visual Basic example")
        If m.Success Then
            Dim file1 As String = File.ReadAllText(Path.Combine(root, "vb", "example", "Program.vb")).Replace(vbCr, "").TrimEnd()
            Expect(m.Groups(1).Value.TrimEnd() = file1, "the example of the page differs from vb/example/Program.vb")
        End If
    End Sub
End Module
