Imports System.Globalization
Imports System.IO
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.FluidFittings

Module Tests
    Private ReadOnly Failures As New List(Of String)()
    Private ReadOnly Inv As CultureInfo = CultureInfo.InvariantCulture

    Function Main(args As String()) As Integer
        Dim root As String = If(args.Length > 0, args(0), Directory.GetCurrentDirectory())
        NumbersOnly()
        SinglePrecision()
        ArrayForm()
        MeasuredForm()
        RejectedInput()
        Replay(root & "/tests/fixtures/values.tsv", False, "ContractionSudden")
        Replay(root & "/tests/fixtures/values.tsv", False, "DiffuserCurved")
        Replay(root & "/tests/fixtures/values_f32.tsv", True, "ExpansionSudden")
        PageNames(root & "/vb/README.md")
        If Failures.Count > 0 Then
            For Each f As String In Failures.Take(20)
                Console.Error.WriteLine(f)
            Next
            Console.Error.WriteLine("Tests: " & Failures.Count.ToString(Inv) & " failures")
            Return 1
        End If
        Console.WriteLine("Tests: ok")
        Return 0
    End Function

    Private Sub Check(ok As Boolean, message As String)
        If Not ok Then Failures.Add(message)
    End Sub

    Private Function Pascal(name As String) As String
        Return String.Concat(name.Split("_"c).Select(Function(p) Char.ToUpperInvariant(p(0)) & p.Substring(1)))
    End Function

    Private Function Num(s As String) As Double
        Select Case s
            Case "nan" : Return Double.NaN
            Case "inf", "+inf" : Return Double.PositiveInfinity
            Case "-inf" : Return Double.NegativeInfinity
            Case Else : Return Double.Parse(s, Inv)
        End Select
    End Function

    Private Sub NumbersOnly()
        Check(FluidFittings.CvToK(10.0, 0.05).ToString("F4", Inv) = "133.5626", "numbers: CvToK")
        Check(FluidFittings.ExpansionSudden(0.05, 0.1).ToString("F6", Inv) = "0.562500", "numbers: ExpansionSudden")
        Check(FluidFittings.MassFlow(Meter.OrificeFlange, 0.1, 0.05, 100.0, 998.0, 0.001, 1.0).ToString("F4", Inv) = "0.5630", "numbers: MassFlow")
    End Sub

    Private Sub SinglePrecision()
        Dim y As Single = FluidFittings.ExpansionSudden(0.05F, 0.1F)
        Check(Math.Abs(CDbl(y) - 0.5625) <= 4.0 * Math.Pow(2, -23), "single: ExpansionSudden " & y.ToString(Inv))
    End Sub

    Private Sub ArrayForm()
        Dim r As UncertainResult = FluidFittings.CvToKPropagate(New Double() {10.0, 0.05}, New Double() {0.5, 0.0})
        Dim m As UncertainResult = FluidFittings.CvToK(New Measured(10.0, 0.5), Measured.Exact(0.05))
        Check(r.StdDev = m.StdDev, "array: propagate and Measured agree")
    End Sub

    Private Sub MeasuredForm()
        Dim m As UncertainResult = FluidFittings.CvToK(New Measured(10.0, 0.5), Measured.Exact(0.05))
        Check(m.Value = FluidFittings.CvToK(10.0, 0.05), "measured: value has the bits of the plain result")
        Check(Math.Abs(m.StdDev - Math.Abs(m.Gradient(0)) * 0.5) <= 1.0E-9 * m.StdDev, "measured: std dev is |gradient| times u")
        Dim w As UncertainResult = FluidFittings.BendMiter(New Measured(179.0, 1.0))
        Check(w.Warnings.Count = 1 AndAlso w.Warnings(0) = "near_limit: angle", "measured: near_limit warning")
        Try
            FluidFittings.CvToK(New Measured(10.0, -1.0), Measured.Exact(0.05))
            Failures.Add("measured: negative std dev must fail")
        Catch e As FluidFittingsException
            Check(e.Kind = ErrorKind.InvalidStdDev AndAlso e.Field = "std_dev", "measured: std dev error " & e.Message)
        End Try
    End Sub

    Private Sub RejectedInput()
        Try
            FluidFittings.ContractionSudden(-0.1, 0.05)
            Failures.Add("rejected: no exception")
        Catch e As FluidFittingsException
            Check(e.Kind = ErrorKind.InvalidInput, "rejected: kind " & e.Kind.ToString())
            Check(e.Field = "d1", "rejected: field " & e.Field)
            Check(e.ArgumentPosition = 0, "rejected: position")
            Check(e.Reason.Length > 0, "rejected: empty reason")
        End Try
    End Sub

    Private Sub Replay(file As String, single As Boolean, name As String)
        Dim eps As Double = If(single, Math.Pow(2, -23), Math.Pow(2, -52))
        Dim wanted As String = If(single, name & "", name)
        Dim rows As Integer = 0
        For Each line As String In File.ReadLines(file)
            If line.Length = 0 OrElse line.StartsWith("#"c) OrElse line.StartsWith("function" & vbTab) Then Continue For
            Dim f As String() = line.Split(vbTab(0))
            If Pascal(f(0)) <> wanted Then Continue For
            Dim args As New List(Of Double)()
            For i As Integer = 1 To 7
                If f(i) <> "-" Then args.Add(Num(f(i)))
            Next
            Dim m As MethodInfo = GetType(FluidFittings).GetMethods(BindingFlags.Public Or BindingFlags.Static).
                FirstOrDefault(Function(q) q.Name = wanted AndAlso q.GetParameters().Length = args.Count _
                    AndAlso (q.ReturnType = GetType(Single)) = single)
            If m Is Nothing Then
                Failures.Add("replay: no method " & wanted)
                Return
            End If
            Dim callArgs As Object() = args.Select(Function(a) If(single, CObj(CSng(a)), CObj(a))).ToArray()
            Dim at As String = Path.GetFileName(file) & " " & wanted & "[" & String.Join(",", args) & "]"
            Dim y As Double
            Try
                y = Convert.ToDouble(m.Invoke(Nothing, callArgs), Inv)
            Catch e As TargetInvocationException When TypeOf e.InnerException Is FluidFittingsException
                Dim x As FluidFittingsException = DirectCast(e.InnerException, FluidFittingsException)
                Dim ok As Boolean = If(f(8) = "NoValue", x.Kind = ErrorKind.NoValue, x.Kind = ErrorKind.InvalidInput AndAlso f(8) = "InvalidInput:" & x.Field)
                Check(f(8) <> "-" AndAlso ok, at & ": expected " & f(8) & ", got " & x.Message)
                rows += 1
                Continue For
            End Try
            If f(8) <> "-" Then
                Failures.Add(at & ": expected " & f(8) & ", got " & y.ToString(Inv))
                Continue For
            End If
            Dim o As Double = Num(f(9))
            Dim bound As Double = Num(f(11)) * eps * Num(f(10))
            Check(Math.Abs(y - o) <= bound, at & ": got " & y.ToString(Inv) & ", oracle " & o.ToString(Inv))
            rows += 1
        Next
        Check(rows >= 5, file & " " & wanted & ": too few rows: " & rows.ToString(Inv))
    End Sub

    Private Sub PageNames(page As String)
        Dim names As New HashSet(Of String)(GetType(FluidFittings).GetMethods(BindingFlags.Public Or BindingFlags.Static).Select(Function(m) m.Name))
        Dim count As Integer = 0
        For Each line As String In File.ReadLines(page)
            Dim h As Match = Regex.Match(line, "^### (\w+)$")
            If h.Success Then
                count += 1
                Check(names.Contains(h.Groups(1).Value), "page: no function " & h.Groups(1).Value)
            End If
        Next
        Check(count >= 70, "page: too few function sections: " & count.ToString(Inv))
    End Sub
End Module
