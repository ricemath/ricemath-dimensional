Imports RiceMath.Dimensional

Module Example
    Sub Main()
        Dim re As Double = Dimensional.Reynolds(998.2, 1.5, 0.05, 0.001002)
        Console.WriteLine("Reynolds number: " & re.ToString(System.Globalization.CultureInfo.InvariantCulture))
        Try
            Dimensional.Reynolds(-1.0, 1.5, 0.05, 0.001002)
        Catch e As DimensionalException
            Console.WriteLine("kind: " & e.Kind.ToString())
            Console.WriteLine("field: " & e.Field)
            Console.WriteLine("reason: " & e.Reason)
        End Try
        Dim u As Uncertain = Dimensional.Reynolds(Measured.Exact(998.2), New Measured(1.5, 0.03), Measured.Exact(0.05), Measured.Exact(0.001002))
        Console.WriteLine("value: " & u.Value.ToString(System.Globalization.CultureInfo.InvariantCulture))
        Console.WriteLine("std_dev: " & u.StdDev.ToString(System.Globalization.CultureInfo.InvariantCulture))
        Console.WriteLine(Dimensional.Mach(New Measured(2.0, 0.1), New Measured(1.0, 0.6)))
    End Sub
End Module
