with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Test_Caller;
with Ricemath_Fluid_Fittings;
with Ricemath_Fluid_Fittings.Basis;
with Ricemath_Fluid_Fittings.Entrance;
with Ricemath_Fluid_Fittings.Valve;
with Ricemath_Fluid_Fittings.Uncertain;

package body Uncertain_Tests
  with SPARK_Mode => Off
is
   --  Checks of the measured overloads: nominal bits, gradients,
   --  covariance, diagnostics and the note text.
   use AUnit.Assertions;
   package U is new Ricemath_Fluid_Fittings.Uncertain (Long_Float);
   package B is new Ricemath_Fluid_Fittings.Basis (Long_Float);
   package E is new Ricemath_Fluid_Fittings.Entrance (Long_Float);
   package V is new Ricemath_Fluid_Fittings.Valve (Long_Float);
   use U;

   procedure Check (Name : String; Good : Boolean);
   procedure Check (Name : String; Good : Boolean) is
   begin
      Assert (Good, Name);
   end Check;

   function Near (A, B : Long_Float) return Boolean
   is (abs (A - B) <= 1.0E-12 * abs B);

   procedure Measured_Basis (T : in out Test) is
      pragma Unreferenced (T);
      Plain       : constant B.N.Result := B.Change_K_Basis (0.5, 0.1, 0.05);
      Both        : constant Call_Result :=
        Change_K_Basis ((0.5, 0.01), (0.1, 0.001), (0.05, 0.001));
      Exact_Call  : constant Call_Result :=
        Change_K_Basis (Exact (0.5), Exact (0.1), Exact (0.05));
      Bad_Dev     : constant Call_Result :=
        Change_K_Basis ((0.5, -1.0), Exact (0.1), Exact (0.05));
      Bad_Input   : constant Call_Result :=
        Change_K_Basis (Exact (0.5), Exact (0.0), Exact (0.05));
      Near_Edge   : constant Call_Result :=
        Change_K_Basis (Exact (0.5), (0.1, 0.01), (0.05, 0.03));
      Correlated  : constant Call_Result :=
        Expansion_Sudden
          ((0.1, 0.001),
           (0.2, 0.002),
           [1      => [1 => 1.0, 2 => 1.0, others => 0.0],
            2      => [1 => 1.0, 2 => 1.0, others => 0.0],
            others => [others => 0.0]]);
      Independent : constant Call_Result :=
        Expansion_Sudden ((0.1, 0.001), (0.2, 0.002));
   begin
      Check ("plain", Plain.Success);
      Check ("measured", Both.Success);
      Check ("nominal bits", Value (Both.Result) = Plain.Value);
      --  Gradient: r4, -4 k r4 / d1, 4 k r4 / d2 with r4 = 0.0625.
      Check ("g1", Near (Both.Gradient (1), 0.0625));
      Check ("g2", Near (Both.Gradient (2), -4.0 * 0.5 * 0.0625 / 0.1));
      Check ("g3", Near (Both.Gradient (3), 4.0 * 0.5 * 0.0625 / 0.05));
      declare
         G1 : constant Long_Float := Both.Gradient (1) * 0.01;
         G2 : constant Long_Float := Both.Gradient (2) * 0.001;
         G3 : constant Long_Float := Both.Gradient (3) * 0.001;
      begin
         Check
           ("variance",
            Near
              (Std_Dev (Both.Result),
               Ricemath_Fluid_Fittings.Float_64.Sqrt
                 (G1 * G1 + G2 * G2 + G3 * G3)));
      end;
      Check
        ("exact",
         Exact_Call.Success and then Std_Dev (Exact_Call.Result) = 0.0);
      Check
        ("bad std_dev",
         not Bad_Dev.Success and then Bad_Dev.Fault.Name = "std_dev");
      Check
        ("plain error kept",
         not Bad_Input.Success and then Bad_Input.Fault.Name = "d1");
      Check
        ("near limit",
         Near_Edge.Success
         and then Image (Note_Of (Near_Edge.Result)) = "near_limit: d2");
      Check ("no note", Image (Note_Of (Both.Result)) = "");
      --  Fully correlated d1 and d2 with the same ratio: deviations add.
      Check
        ("correlation",
         Std_Dev (Correlated.Result) /= Std_Dev (Independent.Result));
      Check
        ("identity default",
         Near
           (Std_Dev (Independent.Result),
            Std_Dev
              (Expansion_Sudden ((0.1, 0.001), (0.2, 0.002), Identity)
                 .Result)));
   end Measured_Basis;

   package Caller is new AUnit.Test_Caller (Test);

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      S.Add_Test (Caller.Create ("measured overloads", Measured_Basis'Access));
      return S;
   end Suite;
end Uncertain_Tests;
