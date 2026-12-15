with Ricemath_Fluid_Fittings.Bend;
with Ricemath_Fluid_Fittings.Contraction;
with Ada.Strings.Unbounded;
with AUnit.Assertions;
with AUnit.Test_Caller;
with Fixture_Support;
with Ricemath_Fluid_Fittings.Basis;
with Ricemath_Fluid_Fittings.Basis_Float_32;
with Ricemath_Fluid_Fittings.Basis_Float_64;

package body Basis_Tests
  with SPARK_Mode => Off
is
   --  Tests use IEEE special values and host floating-point arithmetic.
   use AUnit.Assertions;
   use Ada.Strings.Unbounded;
   use Ricemath_Fluid_Fittings;
   use Fixture_Support;

   generic
      with package B is new Basis (<>);
   package Cases is
      procedure Replay_All (Path : String);
      procedure Check_Properties;
      procedure Check_Errors;
      procedure Fitting_Properties;
      procedure Fitting_Errors;
   end Cases;

   package body Cases is
      use B;
      use N;
      function Input is new Fixture_Support.Input (N);

      package F is new Bend (B.Real);
      package C is new Contraction (B.Real);
      generic
         with package Source is new Numerics (<>);
      function Convert (Y : Source.Result) return Result;
      function Convert (Y : Source.Result) return Result
      is (if Y.Success
          then (True, No_Value, 0, 0, Y.Value)
          else (False, Y.Fault_Kind, Y.Name_Length, Y.Reason_Length, Y.Fault));
      function CF is new Convert (F.N);
      function CC is new Convert (C.N);
      function Bend_Miter (A : B.Real) return Result
      is (CF (F.Bend_Miter (A)));
      function Bend_Rounded (D, R, A, Fd : B.Real) return Result
      is (CF (F.Bend_Rounded (D, R, A, Fd)));
      function Call (R : Row) return Result;
      function Call (R : Row) return Result is
         A : constant B.Real := Input (R.Args (1));
         function Arg (I : Positive) return B.Real
         is (Input (R.Args (I)));
      begin
         if R.Function_Name = "bend_miter" then
            return Bend_Miter (A);
         elsif R.Function_Name = "bend_rounded" then
            return Bend_Rounded (A, Arg (2), Arg (3), Arg (4));
         elsif R.Function_Name = "contraction_sudden" then
            return CC (C.Contraction_Sudden (A, Arg (2)));
         elsif R.Function_Name = "contraction_rounded" then
            return CC (C.Contraction_Rounded (A, Arg (2), Arg (3)));
         elsif R.Function_Name = "contraction_conical" then
            return CC (C.Contraction_Conical (A, Arg (2), Arg (3), Arg (4)));
         end if;
         return CC (C.Contraction_Beveled (A, Arg (2), Arg (3), Arg (4)));
      end Call;
      procedure Evaluate
        (R : Row; Value : out B.Real; Error_Text : out Unbounded_String);
      procedure Evaluate
        (R : Row; Value : out B.Real; Error_Text : out Unbounded_String)
      is
         A : constant B.Real := Input (R.Args (1));
         C : constant B.Real := Input (R.Args (2));
         D : constant B.Real := Input (R.Args (3));
         Y : constant Result :=
           (if R.Function_Name = "change_k_basis"
            then Change_K_Basis (A, C, D)
            elsif R.Function_Name = "pressure_drop"
            then Pressure_Drop (A, C, D)
            elsif R.Function_Name = "k_from_pressure_drop"
            then K_From_Pressure_Drop (A, C, D)
            else Call (R));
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

      --  Given all basis rows, replay checks O, X, P and error names.
      procedure Replay_All (Path : String) is
         Report : Replay_Report;
      begin
         Replay_One (Path, "change_k_basis", Report);
         Assert (Report = (62, 14, 48), "basis replay counts");
         Replay_One (Path, "pressure_drop", Report);
         Assert (Report = (36, 12, 24), "pressure replay counts");
         Replay_One (Path, "k_from_pressure_drop", Report);
         Assert (Report = (32, 14, 0), "inverse replay counts");
         Replay_One (Path, "bend_rounded", Report);
         Assert (Report = (213, 21, 192), "rounded bend counts");
         Replay_One (Path, "bend_miter", Report);
         Assert (Report = (16, 6, 10), "miter counts");
         Replay_One (Path, "contraction_sudden", Report);
         Assert
           (Report
            = (if B.Real'Machine_Mantissa = 24
               then Replay_Report'(31, 11, 20)
               else Replay_Report'(33, 11, 21)),
            "sudden counts");
         Replay_One (Path, "contraction_rounded", Report);
         Assert (Report = (65, 16, 49), "rounded contraction counts");
         Replay_One (Path, "contraction_conical", Report);
         Assert (Report = (117, 21, 96), "conical counts");
         Replay_One
           (("tests/data/contraction_beveled"
             & (if B.Real'Machine_Mantissa = 24 then "_f32" else "")
             & ".tsv"),
            "contraction_beveled",
            Report);
         Assert (Report.Rows = 54, "bevel counts");
      end Replay_All;

      function Value (Y : Result) return B.Real;
      function Value (Y : Result) return B.Real is
      begin
         Assert (Y.Success, "expected a value");
         return Y.Value;
      end Value;
      procedure Close (A, C, K : B.Real);
      procedure Close (A, C, K : B.Real) is
      begin
         Assert (abs (A - C) <= K * Epsilon * abs C, "property bound");
      end Close;
      --  Given fixed flow, changing the basis preserves loss and round trips.
      procedure Check_Properties is
         type Triples is
           array (Positive range <>, Positive range <>) of Long_Float;
         Basis_Data                     : constant Triples (1 .. 3, 1 .. 3) :=
           [[0.5, 0.1, 0.05], [2.0, 0.025, 0.3], [12.0, 1.0, 1.25]];
         Inverse_Data                   : constant Triples (1 .. 3, 1 .. 3) :=
           [[0.3, 1.2, 15.0], [4.0, 998.2, -0.4], [1.0e-3, 850.0, 3.0]];
         K1, D1, D2, K2, V2, Rho, V, Dp : B.Real;
      begin
         for I in Basis_Data'Range (1) loop
            K1 := From_F64 (Basis_Data (I, 1));
            D1 := From_F64 (Basis_Data (I, 2));
            D2 := From_F64 (Basis_Data (I, 3));
            V2 := From_F64 (2.5) * (D1 / D2) * (D1 / D2);
            K2 := Value (Change_K_Basis (K1, D1, D2));
            Close
              (Value (Pressure_Drop (K2, 998.0, V2)),
               Value (Pressure_Drop (K1, 998.0, 2.5)),
               16.0);
            Close (Value (Change_K_Basis (K2, D2, D1)), K1, 16.0);
         end loop;
         for I in Inverse_Data'Range (1) loop
            K1 := From_F64 (Inverse_Data (I, 1));
            Rho := From_F64 (Inverse_Data (I, 2));
            V := From_F64 (Inverse_Data (I, 3));
            Dp := Value (Pressure_Drop (K1, Rho, V));
            Close (Value (K_From_Pressure_Drop (Dp, Rho, V)), K1, 8.0);
         end loop;
      end Check_Properties;
      procedure Fault (Y : Result; Text : String);
      procedure Fault (Y : Result; Text : String) is
      begin
         Assert (not Y.Success, "expected an error: " & Text);
         Assert (Display (Y.Fault) = Text, "wrong error: " & Text);
      end Fault;

      --  Given bad inputs or overflow, calls return the first Rust error.
      procedure Check_Errors is
         Overflow : constant String :=
           "no value: the result is not a finite value of the type";
      begin
         Fault
           (Change_K_Basis (-1.0, 0.0, 0.0),
            "invalid input k1: must be finite and at least 0");
         Fault
           (Change_K_Basis (1.0, 0.0, 0.0),
            "invalid input d1: must be finite and greater than 0");
         Fault
           (Change_K_Basis (1.0, 1.0, -1.0),
            "invalid input d2: must be finite and greater than 0");
         Fault
           (Pressure_Drop (-1.0, 0.0, 0.0),
            "invalid input k: must be finite and at least 0");
         Fault
           (Pressure_Drop (1.0, 0.0, 0.0),
            "invalid input rho: must be finite and greater than 0");
         Fault
           (K_From_Pressure_Drop (-1.0, 0.0, 0.0),
            "invalid input dp: must be finite and at least 0");
         Fault
           (K_From_Pressure_Drop (1.0, 0.0, 0.0),
            "invalid input rho: must be finite and greater than 0");
         Fault
           (K_From_Pressure_Drop (0.0, 1.0, -0.0),
            "invalid input v: must not be 0");
         Fault
           (Pressure_Drop (1.0, 1.0, Input ((Kind => Not_A_Number))),
            "invalid input v: must be finite");
         Fault (Change_K_Basis (Max, One, Two), Overflow);
         Fault (Pressure_Drop (Max, Two, One), Overflow);
         Fault (K_From_Pressure_Drop (Max, One, One), Overflow);
         Fault (K_From_Pressure_Drop (One, One, B.Real'Model_Small), Overflow);
         Assert
           (Value (Pressure_Drop (1.0, 1.0, -0.0)) = Zero,
            "zero velocity gives zero pressure");
         Assert
           (Value (Change_K_Basis (-0.0, 1.0, 2.0)) = Zero,
            "negative zero coefficient is valid");
         Assert
           (Value (K_From_Pressure_Drop (1.0, Max, Max)) = Zero,
            "infinite denominator gives zero");
      end Check_Errors;
      procedure Close (A, D : B.Real);
      procedure Close (A, D : B.Real) is
      begin
         Close (A, D, 16.0);
      end Close;
      function CV (Y : C.N.Result) return B.Real
      is (Value (CC (Y)));
      --  Given valid geometries, limits, scaling and monotonicity match Rust.
      procedure Fitting_Properties is
         Angles                         : constant array (1 .. 5) of B.Real :=
           [10.0, 45.0, 90.0, 135.0, 180.0];
         Betas                          : constant array (1 .. 6) of B.Real :=
           [0.1, 0.3, 0.5, 0.7, 0.9, 0.99];
         Factors                        : constant array (1 .. 4) of B.Real :=
           [0.0, 0.02, 1.0, 100.0];
         Prev_R, Prev_M, Prev_C, Prev_B : B.Real := -One;
         R, M, S, K                     : B.Real;
      begin
         Assert
           (abs (Value (Bend_Miter (90.0)) - From_F64 (1.2020815))
            <= From_F64 (2.0e-7),
            "miter at 90");
         for A of Angles loop
            R := Value (Bend_Rounded (1.0, 1.5, A, 0.02));
            M := Value (Bend_Miter (A));
            Assert (R > Prev_R and M > Prev_M, "bend angle rise");
            Prev_R := R;
            Prev_M := M;
            Close
              (Value (Bend_Rounded (1.0, 1.5, A, 0.0)),
               From_F64 (0.10) * Sin (A * Pi / From_F64 (360.0)));
            Assert
              (R = Value (Bend_Rounded (2.0, 3.0, A, 0.02)), "bend scale");
         end loop;
         for Beta of Betas loop
            S := CV (C.Contraction_Sudden (1.0, Beta));
            K := CV (C.Contraction_Beveled (1.0, Beta, 0.05 * Beta, 30.0));
            Assert (Prev_C < Zero or S < Prev_C, "sudden beta fall");
            Assert (Prev_B < Zero or K < Prev_B, "bevel beta fall");
            Prev_C := S;
            Prev_B := K;
            Close (CV (C.Contraction_Rounded (1.0, Beta, 0.0)), S);
            Close (CV (C.Contraction_Conical (1.0, Beta, 180.0, 0.0)), S);
            Close
              (CV (C.Contraction_Beveled (2.0, 2.0 * Beta, 0.1 * Beta, 30.0)),
               K);
            for A of Angles loop
               if A < From_F64 (180.0) then
                  Close (CV (C.Contraction_Beveled (1.0, Beta, 0.0, A)), S);
               end if;
            end loop;
         end loop;
         Assert
           (abs (CV (C.Contraction_Sudden (1.0, From_F64 (1.0e-6)))
                 - From_F64 (0.5700))
            < From_F64 (1.0e-5),
            "sharp limit");
         Assert (CV (C.Contraction_Sudden (1.0, 1.0)) = Zero, "equal sudden");
         Assert
           (CV (C.Contraction_Rounded (2.5, 2.5, 0.0)) = Zero
            and CV (C.Contraction_Rounded (2.5, 2.5, 2.5)) = Zero,
            "equal rounded");
         for F of Factors loop
            Assert
              (CV (C.Contraction_Conical (1.0, 1.0, 30.0, F)) = Zero
               and CV (C.Contraction_Conical (0.4, 0.4, 180.0, F)) = Zero,
               "equal cone");
         end loop;
      end Fitting_Properties;
      --  Given extreme valid inputs, overflow returns an error value.
      procedure Check_Boundaries;
      procedure Check_Boundaries is
         Angles : constant array (1 .. 3) of B.Real := [10.0, 90.0, 170.0];
         Y      : constant Result := Bend_Rounded (1.0, 1.5, 90.0, Max);
         Z      : constant Result := Bend_Rounded (1.0, Max, 180.0, 0.0);
         Beta   : constant B.Real := One - From_F64 (2.0**(-20));
      begin
         Assert
           (not Y.Success and then Y.Fault.Kind = No_Value, "bend overflow");
         Assert (Z.Success, "overflowing power still permits finite loss");
         Close (Z.Value, From_F64 (0.10));
         for A of Angles loop
            Close
              (CV (C.Contraction_Beveled (1.0, Beta, 0.0, A)),
               CV (C.Contraction_Sudden (1.0, Beta)));
         end loop;
         Assert
           (CV (C.Contraction_Beveled (1.0, 1.0, 0.0, 30.0)) = Zero,
            "equal bevel");
      end Check_Boundaries;
      procedure Fitting_Errors is
         Positive_Text : constant String :=
           ": must be finite and greater than 0";
      begin
         Check_Boundaries;
         Fault
           (Bend_Rounded (0.0, 0.0, 0.0, -1.0),
            "invalid input d" & Positive_Text);
         Fault
           (Bend_Rounded (1.0, 0.0, 0.0, -1.0),
            "invalid input rc" & Positive_Text);
         Fault
           (CC (C.Contraction_Sudden (0.0, 0.0)),
            "invalid input d2" & Positive_Text);
         Fault
           (CC (C.Contraction_Sudden (0.0, 1.0)),
            "invalid input d1" & Positive_Text);
         Fault
           (CC (C.Contraction_Rounded (1.0, 0.5, 0.75)),
            "invalid input rc: rc / d2 must be at most 1");
         Fault
           (CC (C.Contraction_Conical (1.0, 0.5, 30.0, -1.0)),
            "invalid input fd: must be finite and at least 0");
         Fault
           (CC (C.Contraction_Beveled (1.0, 1.0, 0.0, 180.0)),
            "invalid input angle: must be finite, greater than 0 and below 180");
      end Fitting_Errors;
   end Cases;
   package Single is new Cases (Basis_Float_32);
   package Double is new Cases (Basis_Float_64);
   procedure Replay_32 (T : in out Test) is
      pragma Unreferenced (T);
   begin
      Single.Replay_All ("tests/fixtures/values_f32.tsv");
   end Replay_32;
   procedure Replay_64 (T : in out Test) is
      pragma Unreferenced (T);
   begin
      Double.Replay_All ("tests/fixtures/values.tsv");
   end Replay_64;
   procedure Properties (T : in out Test) is
      pragma Unreferenced (T);
   begin
      Single.Check_Properties;
      Double.Check_Properties;
      Single.Check_Errors;
      Double.Check_Errors;
      Single.Fitting_Properties;
      Double.Fitting_Properties;
      Single.Fitting_Errors;
      Double.Fitting_Errors;
   end Properties;
   package Caller is new AUnit.Test_Caller (Test);
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      S.Add_Test (Caller.Create ("basis replay f32", Replay_32'Access));
      S.Add_Test (Caller.Create ("basis replay f64", Replay_64'Access));
      S.Add_Test (Caller.Create ("basis properties", Properties'Access));
      return S;
   end Suite;
end Basis_Tests;
