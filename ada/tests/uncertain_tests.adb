with Ada.Command_Line;
with Ada.Text_IO;
with Ricemath_Fluid_Fittings;
with Ricemath_Fluid_Fittings.Basis;
with Ricemath_Fluid_Fittings.Uncertain;

--  Checks of the measured overloads: plain literals, nominal bits,
--  gradients, covariance, diagnostics and the note text.
procedure Uncertain_Tests with SPARK_Mode => Off is
   package U is new Ricemath_Fluid_Fittings.Uncertain (Long_Float);
   package B is new Ricemath_Fluid_Fittings.Basis (Long_Float);
   use U;
   Failures : Natural := 0;

   procedure Check (Name : String; Good : Boolean);
   procedure Check (Name : String; Good : Boolean) is
   begin
      if not Good then
         Failures := Failures + 1;
         Ada.Text_IO.Put_Line ("FAIL " & Name);
      end if;
   end Check;

   function Near (A, B : Long_Float) return Boolean
   is (abs (A - B) <= 1.0E-12 * abs B);

   Plain : constant B.N.Result := B.Change_K_Basis (0.5, 0.1, 0.05);
   Both  : constant Call_Result :=
     Change_K_Basis ((0.5, 0.01), (0.1, 0.001), (0.05, 0.001));
   Exact_Call : constant Call_Result :=
     Change_K_Basis (Exact (0.5), Exact (0.1), Exact (0.05));
   Bad_Dev : constant Call_Result :=
     Change_K_Basis ((0.5, -1.0), Exact (0.1), Exact (0.05));
   Bad_Input : constant Call_Result :=
     Change_K_Basis (Exact (0.5), Exact (0.0), Exact (0.05));
   Near_Edge : constant Call_Result :=
     Change_K_Basis (Exact (0.5), (0.1, 0.01), (0.05, 0.03));
   Correlated : constant Call_Result :=
     Expansion_Sudden
       ((0.1, 0.001), (0.2, 0.002),
        [1 => [1 => 1.0, 2 => 1.0, others => 0.0],
         2 => [1 => 1.0, 2 => 1.0, others => 0.0],
         others => [others => 0.0]]);
   Independent : constant Call_Result :=
     Expansion_Sudden ((0.1, 0.001), (0.2, 0.002));
begin
   Check ("plain", Plain.Success);
   Check ("measured", Both.Success);
   Check
     ("nominal bits", Value (Both.Result) = Plain.Value);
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
         Near (Std_Dev (Both.Result),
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
   Check ("near limit", Near_Edge.Success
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
           (Expansion_Sudden
              ((0.1, 0.001), (0.2, 0.002), Identity).Result)));
   if Failures = 0 then
      Ada.Text_IO.Put_Line ("UNCERTAIN OK");
   else
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Uncertain_Tests;
