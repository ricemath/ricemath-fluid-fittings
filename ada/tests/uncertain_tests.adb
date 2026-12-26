with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Test_Caller;
with Ricemath_Fluid_Fittings;
with Ricemath_Fluid_Fittings.Basis;
with Ricemath_Fluid_Fittings.Contraction;
with Ricemath_Fluid_Fittings.Diffuser;
with Ricemath_Fluid_Fittings.Entrance;
with Ricemath_Fluid_Fittings.Valve;
with Ricemath_Fluid_Fittings.Orifice_Plate;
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
   package C is new Ricemath_Fluid_Fittings.Contraction (Long_Float);
   package F is new Ricemath_Fluid_Fittings.Diffuser (Long_Float);
   package O is new Ricemath_Fluid_Fittings.Orifice_Plate (Long_Float);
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

   type Fields is array (1 .. 12) of Long_Float;

   --  The overload of the second batch that a reference row names.
   procedure Call_Of
     (Key : String; F : Fields; Res : out Call_Result; Known : out Boolean);
   procedure Call_Of
     (Key : String; F : Fields; Res : out Call_Result; Known : out Boolean)
   is
      function M (I : Positive) return Measured
      is (Exact (F (2 * I)));
   begin
      Known := True;
      if Key = "kv_to_k" then
         Res := Kv_To_K (M (1), M (2));
      elsif Key = "k_to_cv" then
         Res := K_To_Cv (M (1), M (2));
      elsif Key = "cv_to_k" then
         Res := Cv_To_K (M (1), M (2));
      elsif Key = "entrance_rounded" then
         Res := Entrance_Rounded (M (1), M (2));
      elsif Key = "entrance_angled" then
         Res := Entrance_Angled (M (1));
      elsif Key = "entrance_beveled" then
         Res := Entrance_Beveled (M (1), M (2), M (3));
      elsif Key = "entrance_beveled_orifice" then
         Res := Entrance_Beveled_Orifice (M (1), M (2), M (3), M (4));
      elsif Key = "entrance_distance" then
         Res := Entrance_Distance (M (1), M (2));
      elsif Key = "contraction_sudden" then
         Res := Contraction_Sudden (M (1), M (2));
      elsif Key = "contraction_rounded" then
         Res := Contraction_Rounded (M (1), M (2), M (3));
      elsif Key = "contraction_conical" then
         Res := Contraction_Conical (M (1), M (2), M (3), M (4));
      elsif Key = "contraction_beveled" then
         Res := Contraction_Beveled (M (1), M (2), M (3), M (4));
      elsif Key = "diffuser_conical" then
         Res := Diffuser_Conical (M (1), M (2), M (3), M (4));
      elsif Key = "diffuser_curved" then
         Res := Diffuser_Curved (M (1), M (2), M (3));
      elsif Key = "diffuser_pipe_reducer" then
         Res := Diffuser_Pipe_Reducer (M (1), M (2), M (3), M (4), M (5));
      elsif Key = "isa_1932_nozzle_coefficient" then
         Res := Isa_1932_Nozzle_Coefficient (M (1), M (2), M (3));
      elsif Key = "long_radius_nozzle_coefficient" then
         Res := Long_Radius_Nozzle_Coefficient (M (1), M (2), M (3));
      elsif Key = "venturi_nozzle_coefficient" then
         Res := Venturi_Nozzle_Coefficient (M (1), M (2));
      elsif Key = "nozzle_expansibility" then
         Res := Nozzle_Expansibility (M (1), M (2), M (3), M (4), M (5));
      elsif Key = "orifice_expansibility" then
         Res := Orifice_Expansibility (M (1), M (2), M (3), M (4), M (5));
      elsif Key = "orifice_pressure_loss" then
         Res := Orifice_Pressure_Loss (M (1), M (2), M (3), M (4));
      elsif Key = "orifice_loss_coefficient" then
         Res := Orifice_Loss_Coefficient (M (1), M (2), M (3));
      elsif Key = "orifice_quarter_circle_coefficient" then
         Res := Orifice_Quarter_Circle_Coefficient (M (1), M (2));
      elsif Key = "orifice_coefficient_from_loss" then
         Res := Orifice_Coefficient_From_Loss (M (1), M (2), M (3));
      else
         Known := False;
         Res := Entrance_Angled (Exact (45.0));
      end if;
   end Call_Of;

   --  Given the second batch of overloads, when each reference row is
   --  replayed, then value and gradient agree to 1e-9.
   procedure Reference_Rows (T : in out Test) is
      pragma Unreferenced (T);
      use Ada.Text_IO;
      File : File_Type;
      Rows : Natural := 0;

      function Close_To (A, B : Long_Float) return Boolean
      is (abs (A - B) <= 1.0E-9 * Long_Float'Max (abs B, 1.0E-300));
   begin
      Open (File, In_File, "tests/data/uncertain_reference.tsv");
      while not End_Of_File (File) loop
         declare
            Line  : constant String := Get_Line (File);
            Start : Positive := Line'First;
            Key   : String (1 .. 40);
            Klen  : Natural := 0;
            F     : Fields := [others => 0.0];
            Count : Natural := 0;
            Res   : Call_Result := Entrance_Angled (Exact (45.0));
            Known : Boolean;
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               for I in Line'Range loop
                  if Line (I) = ASCII.HT or else I = Line'Last then
                     declare
                        Stop : constant Natural :=
                          (if Line (I) = ASCII.HT then I - 1 else I);
                        Part : constant String := Line (Start .. Stop);
                     begin
                        if Klen = 0 then
                           Klen := Part'Length;
                           Key (1 .. Klen) := Part;
                        else
                           Count := Count + 1;
                           F (Count) := Long_Float'Value (Part);
                        end if;
                        Start := I + 1;
                     end;
                  end if;
               end loop;
               Call_Of (Key (1 .. Klen), F, Res, Known);
               if Known then
                  Rows := Rows + 1;
                  Check (Key (1 .. Klen) & " ok", Res.Success);
                  Check
                    (Key (1 .. Klen) & " value",
                     Close_To (Value (Res.Result), F (1)));
                  for I in 1 .. Res.Count loop
                     Check
                       (Key (1 .. Klen) & " gradient",
                        Close_To (Res.Gradient (I), F (2 * I + 1)));
                  end loop;
               end if;
            end if;
         end;
      end loop;
      Close (File);
      Check ("reference rows replayed", Rows = 39);
   end Reference_Rows;

   --  Given zero deviations, when each overload runs, then the value has
   --  the bits of the plain call.
   procedure Plain_Bits (T : in out Test) is
      pragma Unreferenced (T);
   begin
      Check
        ("kv_to_k withdrawn",
         not Kv_To_K (Exact (30.0), Exact (0.05)).Success);
      Check ("kv_to_k plain withdrawn", not V.Kv_To_K (30.0, 0.05).Success);
      Check
        ("k_to_cv",
         Value (K_To_Cv (Exact (5.0), Exact (0.05)).Result)
         = V.K_To_Cv (5.0, 0.05).Value);
      Check
        ("cv_to_k",
         Value (Cv_To_K (Exact (30.0), Exact (0.05)).Result)
         = V.Cv_To_K (30.0, 0.05).Value);
      Check
        ("rounded",
         Value (Entrance_Rounded (Exact (0.1), Exact (0.02)).Result)
         = E.Entrance_Rounded (0.1, 0.02).Value);
      Check
        ("angled",
         Value (Entrance_Angled (Exact (45.0)).Result)
         = E.Entrance_Angled (45.0).Value);
      Check
        ("distance",
         Value (Entrance_Distance (Exact (0.1), Exact (0.002)).Result)
         = E.Entrance_Distance (0.1, 0.002).Value);
      Check
        ("beveled",
         Value
           (Entrance_Beveled (Exact (0.1), Exact (0.02), Exact (30.0)).Result)
         = E.Entrance_Beveled (0.1, 0.02, 30.0).Value);
      Check
        ("orifice",
         Value
           (Entrance_Beveled_Orifice
              (Exact (0.1), Exact (0.05), Exact (0.02), Exact (30.0))
              .Result)
         = E.Entrance_Beveled_Orifice (0.1, 0.05, 0.02, 30.0).Value);
   end Plain_Bits;

   --  Given correlated inputs, a near limit and a seam, when the overloads
   --  run, then the correlation, the note and the seam rule are kept.
   procedure Correlation_And_Notes (T : in out Test) is
      pragma Unreferenced (T);
      Full    : constant Correlation :=
        [1      => [1 => 1.0, 2 => 1.0, others => 0.0],
         2      => [1 => 1.0, 2 => 1.0, others => 0.0],
         others => [others => 0.0]];
      Same    : constant Call_Result :=
        Cv_To_K ((30.0, 0.3), (0.05, 0.0005), Full);
      Alone   : constant Call_Result := Cv_To_K ((30.0, 0.3), (0.05, 0.0005));
      Edge    : constant Call_Result := K_To_Cv (Exact (5.0), (0.05, 0.03));
      Bad     : constant Call_Result :=
        Entrance_Distance (Exact (0.0), Exact (0.1));
      Corner  : constant Call_Result :=
        Entrance_Distance ((0.1, 0.001), (0.005, 0.0001));
      Rounded : constant Call_Result :=
        Entrance_Rounded ((0.1, 0.001), (0.1, 0.001));
      Far     : constant Call_Result :=
        Entrance_Rounded (Exact (0.1), (0.02, 0.0001));
      G1      : constant Long_Float := Same.Gradient (1) * 0.3;
      G2      : constant Long_Float := Same.Gradient (2) * 0.0005;
   begin
      Check
        ("full correlation",
         Near
           (Std_Dev (Same.Result),
            Ricemath_Fluid_Fittings.Float_64.Sqrt ((G1 + G2) * (G1 + G2))));
      Check
        ("correlation differs",
         Std_Dev (Same.Result) /= Std_Dev (Alone.Result));
      Check
        ("near limit",
         Edge.Success
         and then Image (Note_Of (Edge.Result)) = "near_limit: d");
      Check
        ("plain error kept", not Bad.Success and then Bad.Fault.Name = "d");
      Check
        ("distance seam note",
         Corner.Success
         and then (not Is_Available (Corner.Result)
                   or else Image (Note_Of (Corner.Result)) = "near_limit: t"));
      Check
        ("rounded seam note",
         Rounded.Success
         and then (not Is_Available (Rounded.Result)
                   or else Image (Note_Of (Rounded.Result))
                           = "near_limit: rc"));
      Check
        ("away from the seam",
         Far.Success and then Image (Note_Of (Far.Result)) = "");
   end Correlation_And_Notes;

   --  Given the contraction and diffuser overloads, when they run with
   --  plain inputs, correlation, seams and limits, then bits, variance,
   --  notes and the unavailable output follow the Rust core.
   procedure Contraction_Diffuser (T : in out Test) is
      pragma Unreferenced (T);
      Corr   : constant Correlation :=
        [1      => [1 => 1.0, 2 => 1.0, others => 0.0],
         2      => [1 => 1.0, 2 => 1.0, others => 0.0],
         others => [others => 0.0]];
      Sudden : constant Call_Result :=
        Contraction_Sudden ((0.1, 0.001), (0.05, 0.001));
      Both   : constant Call_Result :=
        Contraction_Sudden ((0.1, 0.001), (0.05, 0.001), Corr);
      Edge   : constant Call_Result :=
        Contraction_Sudden ((0.1, 0.001), (0.0999, 0.001));
      Seam   : constant Call_Result :=
        Diffuser_Conical ((0.05, 0.0), (0.1, 0.0), (20.0, 0.5), (0.02, 0.0));
      Jump   : constant Call_Result :=
        Contraction_Beveled
          ((0.1, 0.0), (0.0999999, 0.00001), (0.02, 0.0), (45.0, 0.0));
      Dev_G  : Long_Float := 0.0;
   begin
      Check
        ("sudden bits",
         Value (Contraction_Sudden (Exact (0.1), Exact (0.05)).Result)
         = C.Contraction_Sudden (0.1, 0.05).Value);
      Check
        ("rounded bits",
         Value
           (Contraction_Rounded (Exact (0.1), Exact (0.05), Exact (0.01))
              .Result)
         = C.Contraction_Rounded (0.1, 0.05, 0.01).Value);
      Check
        ("conical bits",
         Value
           (Contraction_Conical
              (Exact (0.1), Exact (0.05), Exact (60.0), Exact (0.02))
              .Result)
         = C.Contraction_Conical (0.1, 0.05, 60.0, 0.02).Value);
      Check
        ("beveled bits",
         Value
           (Contraction_Beveled
              (Exact (0.1), Exact (0.05), Exact (0.02), Exact (45.0))
              .Result)
         = C.Contraction_Beveled (0.1, 0.05, 0.02, 45.0).Value);
      Check
        ("diffuser conical bits",
         Value
           (Diffuser_Conical
              (Exact (0.05), Exact (0.1), Exact (40.0), Exact (0.02))
              .Result)
         = F.Diffuser_Conical (0.05, 0.1, 40.0, 0.02).Value);
      Check
        ("curved bits",
         Value
           (Diffuser_Curved (Exact (0.05), Exact (0.1), Exact (0.1)).Result)
         = F.Diffuser_Curved (0.05, 0.1, 0.1).Value);
      Check
        ("pipe reducer bits",
         Value
           (Diffuser_Pipe_Reducer
              (Exact (0.05),
               Exact (0.1),
               Exact (0.2),
               Exact (0.02),
               Exact (0.02))
              .Result)
         = F.Diffuser_Pipe_Reducer (0.05, 0.1, 0.2, 0.02, 0.02).Value);
      --  Full covariance: the correlated variance is (g1 u1 + g2 u2) ^ 2.
      Check ("sudden ok", Sudden.Success and then Both.Success);
      Dev_G := abs (Sudden.Gradient (1) * 0.001 + Sudden.Gradient (2) * 0.001);
      Check ("correlated variance", Near (Std_Dev (Both.Result), Dev_G));
      Check
        ("near limit",
         Edge.Success
         and then Image (Note_Of (Edge.Result)) = "near_limit: d1");
      Check
        ("diffuser seam",
         Seam.Success
         and then (not Is_Available (Seam.Result)
                   or else Image (Note_Of (Seam.Result))
                           = "near_limit: angle"));
      Check
        ("beveled jump", Jump.Success and then not Is_Available (Jump.Result));
      Check
        ("plain error kept",
         not Contraction_Sudden (Exact (0.05), Exact (0.1)).Success);
   end Contraction_Diffuser;

   --  Given the meter overloads, when a gradient is compared with a central
   --  difference of the value, then they agree; at the orifice seam the
   --  result has a near_limit note.
   procedure Meter_Forms (T : in out Test) is
      pragma Unreferenced (T);
      Orifice_Meter : constant Ricemath_Fluid_Fittings.Meter :=
        (Kind        => Ricemath_Fluid_Fittings.Orifice,
         Arrangement => Ricemath_Fluid_Fittings.Flange);
      Plain         : constant O.N.Result :=
        O.Orifice_Coefficient
          (0.2, 0.1, 1.0E5, Ricemath_Fluid_Fittings.Corner);
      Exact_Call    : constant Call_Result :=
        Orifice_Coefficient
          (Exact (0.2),
           Exact (0.1),
           Exact (1.0E5),
           Ricemath_Fluid_Fittings.Corner);
      Seam          : constant Call_Result :=
        Orifice_Coefficient
          ((0.0712, 0.0005),
           Exact (0.03),
           Exact (1.0E5),
           Ricemath_Fluid_Fittings.Corner);
      Base          : constant Fields :=
        [0.1, 0.05, 10_000.0, 998.0, 1.0E-3, 0.99, others => 0.0];

      function Mass
        (X : Fields; I : Positive; Step : Long_Float) return Long_Float;
      function Mass
        (X : Fields; I : Positive; Step : Long_Float) return Long_Float
      is
         Y : Fields := X;
      begin
         Y (I) := Y (I) + Step;
         return
           Value
             (Mass_Flow
                (Orifice_Meter,
                 Exact (Y (1)),
                 Exact (Y (2)),
                 Exact (Y (3)),
                 Exact (Y (4)),
                 Exact (Y (5)),
                 Exact (Y (6)))
                .Result);
      end Mass;

      Mass_Call : constant Call_Result :=
        Mass_Flow
          (Orifice_Meter,
           Exact (Base (1)),
           Exact (Base (2)),
           Exact (Base (3)),
           Exact (Base (4)),
           Exact (Base (5)),
           Exact (Base (6)));
      Press     : constant Call_Result :=
        Differential_Pressure
          (Orifice_Meter,
           Exact (0.1),
           Exact (0.05),
           Exact (2.0),
           Exact (998.0),
           Exact (1.0E-3),
           Exact (1.0));
   begin
      Check ("plain ok", Plain.Success and then Exact_Call.Success);
      Check ("coefficient bits", Value (Exact_Call.Result) = Plain.Value);
      Check
        ("seam note",
         Seam.Success
         and then Image (Note_Of (Seam.Result)) = "near_limit: d");
      Check ("mass flow ok", Mass_Call.Success);
      for I in 1 .. 6 loop
         declare
            H  : constant Long_Float := 1.0E-6 * Base (I);
            Fd : constant Long_Float :=
              (Mass (Base, I, H) - Mass (Base, I, -H)) / (2.0 * H);
         begin
            Check
              ("mass flow slope",
               abs (Fd - Mass_Call.Gradient (I))
               <= 1.0E-5 * abs Mass_Call.Gradient (I));
         end;
      end loop;
      Check ("pressure ok", Press.Success);
      Check
        ("nozzle meter withdrawn",
         not Differential_Pressure
               ((Kind => Ricemath_Fluid_Fittings.Venturi_Nozzle),
                Exact (0.1),
                Exact (0.05),
                Exact (2.0),
                Exact (998.0),
                Exact (1.0E-3),
                Exact (1.0))
               .Success);
      Check
        ("bad throat kept",
         not Venturi_Nozzle_Coefficient (Exact (0.05), Exact (0.1)).Success);
   end Meter_Forms;

   package Caller is new AUnit.Test_Caller (Test);

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      S.Add_Test (Caller.Create ("measured overloads", Measured_Basis'Access));
      S.Add_Test (Caller.Create ("reference rows", Reference_Rows'Access));
      S.Add_Test (Caller.Create ("plain bits", Plain_Bits'Access));
      S.Add_Test
        (Caller.Create
           ("correlation and notes", Correlation_And_Notes'Access));
      S.Add_Test
        (Caller.Create
           ("contraction and diffuser", Contraction_Diffuser'Access));
      S.Add_Test (Caller.Create ("meter forms", Meter_Forms'Access));
      return S;
   end Suite;
end Uncertain_Tests;
