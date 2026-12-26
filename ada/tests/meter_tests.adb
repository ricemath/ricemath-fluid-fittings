with Ada.Strings.Unbounded;
with Ada.Unchecked_Conversion;
with Interfaces;
with AUnit.Assertions;
with AUnit.Test_Caller;
with Fixture_Support;
with Ricemath_Fluid_Fittings.Flow;
with Ricemath_Fluid_Fittings.Valve;

package body Meter_Tests
  with SPARK_Mode => Off
is
   --  Tests use IEEE special values and host floating-point arithmetic.
   use AUnit.Assertions;
   use Ada.Strings.Unbounded;
   use Ricemath_Fluid_Fittings;
   use Fixture_Support;

   generic
      with package N is new Numerics (<>);
   package Cases is
      procedure Replay_All (Path : String);
      procedure Check_Properties;
   end Cases;

   package body Cases is
      use N;
      subtype Num is N.Real;
      type Nums is array (Positive range <>) of Num;
      package FL is new Flow (Num);
      package VA is new Valve (Num);
      function Bits_32 is new
        Ada.Unchecked_Conversion (Interfaces.Unsigned_32, Float);
      function Bits_64 is new
        Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);

      function Input (A : Numeric) return Num;
      function Input (A : Numeric) return Num is
         U32 : Interfaces.Unsigned_32;
         U64 : Interfaces.Unsigned_64;
      begin
         case A.Kind is
            when Finite            =>
               return From_F64 (A.Value);

            when Not_A_Number      =>
               U32 := 16#7fc0_0000#;
               U64 := 16#7ff8_0000_0000_0000#;

            when Positive_Infinity =>
               U32 := 16#7f80_0000#;
               U64 := 16#7ff0_0000_0000_0000#;

            when Negative_Infinity =>
               U32 := 16#ff80_0000#;
               U64 := 16#fff0_0000_0000_0000#;

            when Absent            =>
               raise Fixture_Error with "missing argument";
         end case;
         if Num'Machine_Mantissa = 24 then
            return Num (Bits_32 (U32));
         end if;
         return Num (Bits_64 (U64));
      end Input;

      --  Codes: 0-2 orifice taps, 3 ISA 1932, 4 long radius, 5 venturi.
      function Meter_Of (Code : Long_Float) return Meter
      is (case Integer (Code) is
            when 0 .. 2 => (Orifice, Taps'Val (Integer (Code))),
            when 3      => (Kind => Isa_1932_Nozzle),
            when 4      => (Kind => Long_Radius_Nozzle),
            when others => (Kind => Venturi_Nozzle));

      function Lift_Flow (Y : FL.N.Result) return N.Result
      is (if Y.Success
          then (True, No_Value, 0, 0, Y.Value)
          else (False, Y.Fault_Kind, Y.Name_Length, Y.Reason_Length, Y.Fault));
      function Lift_Valve (Y : VA.N.Result) return N.Result
      is (if Y.Success
          then (True, No_Value, 0, 0, Y.Value)
          else (False, Y.Fault_Kind, Y.Name_Length, Y.Reason_Length, Y.Fault));
      function MF (M : Meter; D, D_O, Dp, Rho, Mu, Eps : Num) return N.Result
      is (Lift_Flow (FL.Mass_Flow (M, D, D_O, Dp, Rho, Mu, Eps)));
      function DPF (M : Meter; D, D_O, Qm, Rho, Mu, Eps : Num) return N.Result
      is (Lift_Flow (FL.Differential_Pressure (M, D, D_O, Qm, Rho, Mu, Eps)));
      function V_Cv_To_Kv (X : Num) return N.Result
      is (Lift_Valve (VA.Cv_To_Kv (X)));
      function V_Kv_To_Cv (X : Num) return N.Result
      is (Lift_Valve (VA.Kv_To_Cv (X)));
      function V_K_To_Kv (X, Y : Num) return N.Result
      is (Lift_Valve (VA.K_To_Kv (X, Y)));
      function V_Kv_To_K (X, Y : Num) return N.Result
      is (Lift_Valve (VA.Kv_To_K (X, Y)));
      function V_K_To_Cv (X, Y : Num) return N.Result
      is (Lift_Valve (VA.K_To_Cv (X, Y)));
      function V_Cv_To_K (X, Y : Num) return N.Result
      is (Lift_Valve (VA.Cv_To_K (X, Y)));

      function Call (R : Row) return N.Result;
      function Call (R : Row) return N.Result is
         Name : constant String := To_String (R.Function_Name);
         function Arg (I : Positive) return Num
         is (Input (R.Args (I)));
         function Flow_Meter return Meter
         is (Meter_Of (R.Args (1).Value));
      begin
         if Name = "mass_flow" then
            return
              Lift_Flow
                (FL.Mass_Flow
                   (Flow_Meter,
                    Arg (2),
                    Arg (3),
                    Arg (4),
                    Arg (5),
                    Arg (6),
                    Arg (7)));
         elsif Name = "differential_pressure" then
            return
              Lift_Flow
                (FL.Differential_Pressure
                   (Flow_Meter,
                    Arg (2),
                    Arg (3),
                    Arg (4),
                    Arg (5),
                    Arg (6),
                    Arg (7)));
         elsif Name = "cv_to_kv" then
            return Lift_Valve (VA.Cv_To_Kv (Arg (1)));
         elsif Name = "kv_to_cv" then
            return Lift_Valve (VA.Kv_To_Cv (Arg (1)));
         elsif Name = "k_to_kv" then
            return Lift_Valve (VA.K_To_Kv (Arg (1), Arg (2)));
         elsif Name = "kv_to_k" then
            return Lift_Valve (VA.Kv_To_K (Arg (1), Arg (2)));
         elsif Name = "k_to_cv" then
            return Lift_Valve (VA.K_To_Cv (Arg (1), Arg (2)));
         elsif Name = "cv_to_k" then
            return Lift_Valve (VA.Cv_To_K (Arg (1), Arg (2)));
         end if;
         raise Fixture_Error with "unknown function " & Name;
      end Call;

      procedure Evaluate
        (R : Row; Value : out Num; Error_Text : out Unbounded_String);
      procedure Evaluate
        (R : Row; Value : out Num; Error_Text : out Unbounded_String)
      is
         Y : constant N.Result := Call (R);
      begin
         Value := Zero;
         if Y.Success then
            Value := Y.Value;
            Error_Text := To_Unbounded_String ("-");
         elsif Y.Fault.Kind = Invalid_Input then
            Error_Text := To_Unbounded_String ("InvalidInput:" & Y.Fault.Name);
         else
            Assert (Y.Fault.Kind = No_Value, "unexpected error kind");
            Error_Text := To_Unbounded_String ("NoValue");
         end if;
      end Evaluate;
      procedure Replay_One is new Fixture_Support.Replay (N, Evaluate);

      --  Given the fixture rows of each function, when replayed, then every
      --  row passes, error rows by error kind and input name.
      procedure Replay_All (Path : String) is
         procedure Check (Name : String);
         procedure Check (Name : String) is
            Report : Replay_Report;
         begin
            Replay_One (Path, Name, Report);
            if not Fixture_Support.Withdrawn (Name) then
               Assert (Report.Rows > 5, Name & " rows");
               Assert (Report.Error_Rows > 0, Name & " error rows");
            end if;
         end Check;
      begin
         Check ("mass_flow");
         Check ("differential_pressure");
         Check ("cv_to_kv");
         Check ("kv_to_cv");
         Check ("k_to_kv");
         Check ("kv_to_k");
         Check ("k_to_cv");
         Check ("cv_to_k");
      end Replay_All;

      function Close (A, B, Tolerance : Num) return Boolean
      is (abs (A - B) <= Tolerance * abs (B));

      procedure Expect (Y : N.Result; Name : String; Message : String);
      procedure Expect (Y : N.Result; Name : String; Message : String) is
      begin
         Assert (not Y.Success, Message & ": error expected");
         Assert (Y.Fault.Kind = Invalid_Input, Message & ": kind");
         Assert (Y.Fault.Name = Name, Message & ": name " & Y.Fault.Name);
      end Expect;

      --  Ports of the Rust tests of the flow and valve modules.
      procedure Check_Properties is
         Meters : constant array (1 .. 6) of Meter :=
           [(Orifice, Corner),
            (Orifice, Flange),
            (Orifice, D_And_Half_D),
            (Kind => Isa_1932_Nozzle),
            (Kind => Long_Radius_Nozzle),
            (Kind => Venturi_Nozzle)];
         Tight  : constant Num :=
           (if Num'Machine_Mantissa = 24 then 1.0e-4 else 1.0e-12);
         Dps    : constant array (1 .. 3) of Num := [1.0e2, 1.0e4, 1.0e5];
         Last   : Num;
      begin
         --  Given water and beta 0.5, pressure recovered from flow agrees.
         for M of Meters loop
            for Dp of Dps loop
               declare
                  Q : constant N.Result :=
                    MF (M, 0.1, 0.05, Dp, 998.0, 1.0e-3, 1.0);
               begin
                  Assert (Q.Success, "mass flow");
                  declare
                     P : constant N.Result :=
                       DPF (M, 0.1, 0.05, Q.Value, 998.0, 1.0e-3, 1.0);
                  begin
                     Assert
                       (P.Success and then Close (P.Value, Dp, Tight),
                        "round trip");
                  end;
               end;
            end loop;
            --  Given each meter, when pressure rises, then flow rises.
            Last := 0.0;
            for Dp of Dps loop
               declare
                  Q : constant N.Result :=
                    MF (M, 0.1, 0.05, Dp, 998.0, 1.0e-3, 1.0);
               begin
                  Assert (Q.Value > Last, "flow rises");
                  Last := Q.Value;
               end;
            end loop;
            --  Given invalid inputs, the first bad argument is named.
            for Eps of Nums'[0.0, 1.5] loop
               Expect
                 (MF (M, 0.1, 0.05, 100.0, 998.0, 1.0e-3, Eps),
                  "epsilon",
                  "epsilon");
               Expect
                 (DPF (M, 0.1, 0.05, 100.0, 998.0, 1.0e-3, Eps),
                  "epsilon",
                  "epsilon");
            end loop;
            for D_O of Nums'[0.1, 0.2] loop
               Expect
                 (MF (M, 0.1, D_O, 100.0, 998.0, 1.0e-3, 1.0), "d_o", "d_o");
            end loop;
            Expect (MF (M, 0.1, 0.05, 100.0, 998.0, 0.0, 1.0), "mu", "mu");
            Expect (DPF (M, 0.1, 0.05, 0.0, 998.0, 1.0e-3, 1.0), "qm", "qm");
         end loop;
         --  Given a venturi nozzle, when pressure quadruples, flow doubles.
         for Dp of Dps loop
            declare
               V : constant Meter := (Kind => Venturi_Nozzle);
               A : constant N.Result :=
                 MF (V, 0.1, 0.05, Dp, 998.0, 1.0e-3, 1.0);
               B : constant N.Result :=
                 MF (V, 0.1, 0.05, 4.0 * Dp, 998.0, 1.0e-3, 1.0);
            begin
               Assert
                 (Close (B.Value, 2.0 * A.Value, 16.0 * Epsilon),
                  "sqrt scaling");
            end;
         end loop;
         --  Given valve constants, they match the Rust constants.
         Assert
           (abs (To_F64 (V_Cv_To_Kv (1.0).Value) - 0.864_977_655_442_301_8)
            < (if Num'Machine_Mantissa = 24 then 1.0e-6 else 1.0e-15),
            "kv per cv");
         --  Given a valve K and d, conversions round trip and scale.
         for K of Nums'[0.5, 2.0, 30.0] loop
            declare
               Kv : constant N.Result := V_K_To_Kv (K, 0.05);
               Cv : constant N.Result := V_K_To_Cv (K, 0.05);
            begin
               Assert
                 (Close (V_Kv_To_K (Kv.Value, 0.05).Value, K, 16.0 * Epsilon),
                  "kv_to_k");
               Assert
                 (Close (V_Cv_To_K (Cv.Value, 0.05).Value, K, 32.0 * Epsilon),
                  "cv_to_k");
               Assert
                 (Close (V_Kv_To_Cv (Kv.Value).Value, Cv.Value, 8.0 * Epsilon),
                  "kv_to_cv");
            end;
         end loop;
         Assert
           (Close
              (V_K_To_Kv (2.0, 0.2).Value,
               4.0 * V_K_To_Kv (2.0, 0.1).Value,
               8.0 * Epsilon),
            "kv grows with d squared");
         Expect (V_Cv_To_Kv (0.0), "cv", "cv");
         Expect (V_K_To_Kv (1.0, -1.0), "d", "d");
         Expect (V_Kv_To_K (0.0, 1.0), "kv", "kv");
         Expect (V_Cv_To_K (1.0, 0.0), "d", "cv_to_k d");
      end Check_Properties;
   end Cases;

   package Single is new Cases (Float_32);
   package Double is new Cases (Float_64);

   procedure Replay_Both (T : in out Test) is
      pragma Unreferenced (T);
   begin
      Single.Replay_All ("tests/fixtures/values_f32.tsv");
      Double.Replay_All ("tests/fixtures/values.tsv");
   end Replay_Both;

   procedure Properties (T : in out Test) is
      pragma Unreferenced (T);
   begin
      Single.Check_Properties;
      Double.Check_Properties;
   end Properties;

   package Caller is new AUnit.Test_Caller (Test);

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      S.Add_Test
        (Caller.Create
           ("flow and valve replay f32 and f64", Replay_Both'Access));
      S.Add_Test
        (Caller.Create ("flow and valve properties", Properties'Access));
      return S;
   end Suite;
end Meter_Tests;
