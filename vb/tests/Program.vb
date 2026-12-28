Imports System.Globalization
Imports System.IO
Imports System.Reflection
Imports RiceMath.Dimensional

' Given the data files that the C# tests replay, when Visual Basic calls one function of each form,
' then each result agrees at the tolerance of the C# tests. Exit code 1 means a test failed.
Module Program
    Private ReadOnly Failures As New List(Of String)
    Private Rows As Integer

    Function Main(args As String()) As Integer
        Dim root As String = If(args.Length > 0, args(0), Directory.GetCurrentDirectory())
        Dim names As String() = {"Numbers", "Singles", "Exact", "Measured", "Error", "PageNames"}
        Dim runs As Action(Of String)() = {AddressOf Numbers, AddressOf Singles, AddressOf Exact, AddressOf MeasuredForm, AddressOf RejectedInput, AddressOf PageNames}
        For i As Integer = 0 To runs.Length - 1
            Dim before As Integer = Failures.Count
            Try
                runs(i)(root)
            Catch e As Exception
                Failures.Add(names(i) & ": " & e.Message)
            End Try
            Console.WriteLine(names(i) & ": " & If(Failures.Count = before, "ok", "FAILED"))
        Next
        For Each f As String In Failures.Take(20)
            Console.Error.WriteLine(f)
        Next
        If Failures.Count > 0 OrElse Rows < 100 Then
            Console.Error.WriteLine("failed; rows checked: " & Rows.ToString(CultureInfo.InvariantCulture))
            Return 1
        End If
        Console.WriteLine("all tests passed, rows checked: " & Rows.ToString(CultureInfo.InvariantCulture))
        Return 0
    End Function

    Private Function Num(text As String) As Double
        Select Case text.ToLowerInvariant()
            Case "nan" : Return Double.NaN
            Case "inf", "+inf", "infinity" : Return Double.PositiveInfinity
            Case "-inf", "-infinity" : Return Double.NegativeInfinity
            Case Else : Return Double.Parse(text, CultureInfo.InvariantCulture)
        End Select
    End Function

    Private Function DataRows(root As String, relPath As String, name As String) As List(Of String())
        Dim result As New List(Of String())
        For Each line As String In File.ReadAllLines(Path.Combine(root, relPath))
            If line.StartsWith("#", StringComparison.Ordinal) Then Continue For
            Dim c As String() = line.Split(vbTab(0))
            If c(0) = name Then result.Add(c)
        Next
        Return result
    End Function

    Private Function ErrorName(x As DimensionalException) As String
        Return If(x.Kind = ErrorKind.NoValue, "NoValue", "InvalidInput:" & x.Field)
    End Function

    ' Numbers only: Reynolds with Double.
    Private Sub Numbers(root As String)
        For Each c As String() In DataRows(root, "tests/fixtures/values.tsv", "reynolds")
            Dim a As Double() = c(1).Split(","c).Select(AddressOf Num).ToArray()
            Rows += 1
            Try
                Dim y As Double = Dimensional.Reynolds(a(0), a(1), a(2), a(3))
                If c(2) <> "-" Then
                    Failures.Add("reynolds(" & c(1) & "): expected error " & c(2))
                ElseIf Math.Abs(y - Num(c(3))) > Num(c(5)) * (Math.Pow(2, -52) * Num(c(4)) + 2.2250738585072014E-308) Then
                    Failures.Add("reynolds(" & c(1) & "): value " & y.ToString("R", CultureInfo.InvariantCulture))
                End If
            Catch x As DimensionalException
                If ErrorName(x) <> c(2) Then Failures.Add("reynolds(" & c(1) & "): error " & ErrorName(x))
            End Try
        Next
    End Sub

    ' Single: Reynolds with Single.
    Private Sub Singles(root As String)
        For Each c As String() In DataRows(root, "tests/fixtures/values_f32.tsv", "reynolds")
            Dim a As Single() = c(1).Split(","c).Select(Function(t) CSng(Num(t))).ToArray()
            Rows += 1
            Try
                Dim y As Single = Dimensional.Reynolds(a(0), a(1), a(2), a(3))
                If c(2) <> "-" Then
                    Failures.Add("reynolds f32(" & c(1) & "): expected error " & c(2))
                ElseIf Math.Abs(CDbl(y) - Num(c(3))) > Num(c(5)) * (Math.Pow(2, -23) * Num(c(4)) + 1.17549435E-38) Then
                    Failures.Add("reynolds f32(" & c(1) & "): value " & y.ToString("R", CultureInfo.InvariantCulture))
                End If
            Catch x As DimensionalException
                If ErrorName(x) <> c(2) Then Failures.Add("reynolds f32(" & c(1) & "): error " & ErrorName(x))
            End Try
        Next
    End Sub

    Private Function Variables(p As String(), n As Integer) As Dimension()
        Dim v(n - 1) As Dimension
        For i As Integer = 0 To n - 1
            v(i) = Dimension.FromArray(p.Skip(1 + 7 * i).Take(7).Select(AddressOf Integer.Parse).ToArray())
        Next
        Return v
    End Function

    ' Array (Rank), structure (ParseDimension) and record (Catalog) against exact.tsv.
    Private Sub Exact(root As String)
        For Each name As String In {"rank", "parse_dimension", "catalog"}
            For Each c As String() In DataRows(root, "tests/fixtures/exact.tsv", name)
                If c(2) = "InvalidInput:out" OrElse c(2) = "InvalidInput:buf" Then Continue For
                Rows += 1
                Try
                    Dim got As String
                    Select Case name
                        Case "rank"
                            Dim p As String() = c(1).Split(","c)
                            got = Dimensional.Rank(Variables(p, Integer.Parse(p(0)))).ToString(CultureInfo.InvariantCulture)
                        Case "parse_dimension"
                            got = String.Join(",", Dimensional.ParseDimension(c(1)).ToArray())
                        Case Else
                            Dim n As NamedNumber = Dimensional.Catalog(Integer.Parse(c(1)))
                            Dim f As String = String.Join(";", n.Factors.Select(Function(x) x.Name & ":" & x.Exponent & ":" & String.Join(",", x.Dimension.ToArray())))
                            got = n.Symbol & "|" & n.Name & "|" & n.Function & "|" & n.Definition & "|" & n.Denominator & "|" & f
                    End Select
                    If c(2) <> "-" Then
                        Failures.Add(name & "(" & c(1) & "): expected error " & c(2))
                    ElseIf got <> c(3) Then
                        Failures.Add(name & "(" & c(1) & "): got " & got & " but the file has " & c(3))
                    End If
                Catch x As DimensionalException
                    If ErrorName(x) <> c(2) Then Failures.Add(name & "(" & c(1) & "): error " & ErrorName(x))
                End Try
            Next
        Next
    End Sub

    ' Measured number with a standard deviation, against tests/data/uncertain_reference.tsv.
    Private Sub MeasuredForm(root As String)
        Dim count As Integer = 0
        For Each c As String() In DataRows(root, "tests/data/uncertain_reference.tsv", "flow::reynolds")
            If Num(c(3)) <> 0.0 Then Continue For
            Dim v As Double() = c(1).Split(","c).Select(AddressOf Num).ToArray()
            Dim s As Double() = c(2).Split(","c).Select(AddressOf Num).ToArray()
            Dim grad As Double() = c(4).Split(","c).Select(AddressOf Num).ToArray()
            Dim want As Double = Num(c(5))
            Dim rtol As Double = Math.Max(Num(c(6)), 1.0E-12)
            Dim u As Uncertain = Dimensional.Reynolds(New Measured(v(0), s(0)), New Measured(v(1), s(1)), New Measured(v(2), s(2)), New Measured(v(3), s(3)))
            Dim plain As Double = Dimensional.Reynolds(v(0), v(1), v(2), v(3))
            Rows += 1
            count += 1
            If BitConverter.DoubleToInt64Bits(plain) <> BitConverter.DoubleToInt64Bits(u.Value) Then Failures.Add("measured: value bits differ")
            If Math.Abs(u.StdDev - want) > rtol * Math.Abs(want) + 1.0E-300 Then Failures.Add("measured: std_dev " & u.StdDev.ToString("R", CultureInfo.InvariantCulture))
            For i As Integer = 0 To 3
                If Math.Abs(u.Gradient(i) - grad(i)) > rtol * Math.Abs(grad(i)) + 1.0E-300 Then Failures.Add("measured: gradient " & i.ToString(CultureInfo.InvariantCulture))
            Next
        Next
        If count = 0 Then Failures.Add("measured: no rows replayed")
        Dim near As Uncertain = Dimensional.Mach(New Measured(2.0, 0.1), New Measured(1.0, 0.6))
        If near.Warnings.Count <> 1 OrElse Not near.Warnings(0).Contains("near_limit", StringComparison.Ordinal) Then Failures.Add("measured: near_limit warning missing")
    End Sub

    ' A rejected input throws an exception with the kind and the field.
    Private Sub RejectedInput(root As String)
        Rows += 1
        Try
            Dimensional.Reynolds(-1.0, 1.0, 1.0, 1.0)
            Failures.Add("error: no exception")
        Catch e As DimensionalException
            If e.Kind <> ErrorKind.InvalidInput OrElse e.Field <> "rho" OrElse e.Reason.Length = 0 Then
                Failures.Add("error: kind " & e.Kind.ToString() & ", field " & e.Field)
            End If
        End Try
        If Dimensional.Reynolds(1.0, 1.0, 1.0, 1.0) <> 1.0 Then Failures.Add("error: a good call fails after an error")
    End Sub

    ' Each function name on the page vb/README.md exists in the assembly.
    Private Sub PageNames(root As String)
        Dim page As String = File.ReadAllText(Path.Combine(root, "vb", "README.md"))
        Dim exported As New HashSet(Of String)(GetType(Dimensional).GetMethods(BindingFlags.Public Or BindingFlags.Static).Select(Function(m) m.Name), StringComparer.OrdinalIgnoreCase)
        Dim seen As Integer = 0
        For Each line As String In page.Split(vbLf(0))
            If Not line.StartsWith("### ", StringComparison.Ordinal) Then Continue For
            Dim name As String = line.Substring(4).Trim().Trim("`"c)
            If name.Contains("::", StringComparison.Ordinal) Then Continue For
            seen += 1
            If Not exported.Contains(name) Then Failures.Add("page names " & name & ", the assembly has no such function")
        Next
        If seen = 0 Then Failures.Add("page has no function heading")
        Rows += seen
    End Sub
End Module
