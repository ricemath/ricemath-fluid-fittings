Imports System.Globalization
Imports RiceMath.FluidFittings

Module Example
    Sub Main()
        Dim c As CultureInfo = CultureInfo.InvariantCulture
        Console.WriteLine(FluidFittings.CvToK(10.0, 0.05).ToString("F6", c))
        Console.WriteLine(FluidFittings.ExpansionSudden(0.05, 0.1).ToString("F6", c))
        Dim flow As Double = FluidFittings.MassFlow(Meter.OrificeCorner, 0.1, 0.05, 100.0, 998.0, 0.001, 1.0)
        Console.WriteLine(flow.ToString("F6", c) & " kg/s")
        Dim r As UncertainResult = FluidFittings.CvToK(New Measured(10.0, 0.5), Measured.Exact(0.05))
        Console.WriteLine(r.StdDev.ToString("F6", c))
        Console.WriteLine(FluidFittings.BendMiter(New Measured(179.0, 1.0)))
        Try
            FluidFittings.ContractionSudden(-0.1, 0.05)
        Catch e As FluidFittingsException
            Console.WriteLine(e.Kind.ToString())
            Console.WriteLine(e.Field)
            Console.WriteLine(e.Reason)
        End Try
    End Sub
End Module
