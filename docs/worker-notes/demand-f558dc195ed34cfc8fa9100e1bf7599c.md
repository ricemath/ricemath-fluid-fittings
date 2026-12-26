Run notes: last review failure is C# UncertainTests.Plain calling MassFlow with a withdrawn meter (NoValue thrown).
Plan: fix csharp/tests/UncertainTests.cs to use an orifice meter, or expect the error.
C# tests fixed (orifice meter, CvToKPropagate, 39 rows); dotnet build/format/test pass. Done.
