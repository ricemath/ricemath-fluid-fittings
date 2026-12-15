with Ada.Unchecked_Conversion;
with Interfaces;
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
      procedure Fitting_Limits;
   end Cases;

   package body Cases is
      use B;
      use N;
      function Bits_32 is new
        Ada.Unchecked_Conversion (Interfaces.Unsigned_32, Float);
      function Bits_64 is new
        Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);
      function Input (A : Numeric) return B.Real;
      function Input (A : Numeric) return B.Real is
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
               raise Fixture_Error with "missing basis argument";
         end case;
         if B.Real'Machine_Mantissa = 24 then
            return B.Real (Bits_32 (U32));
         end if;
         return B.Real (Bits_64 (U64));
      end Input;

      package F is new Bend (B.Real);
      package C is new Contraction (B.Real);
      generic
         with package Source is new Numerics (B.Real);
      function Convert (Y : Source.Result) return Result;
      function Convert (Y : Source.Result) return Result
      is (if Y.Success
          then (True, No_Value, 0, 0, Y.Value)
          else (False, Y.Fault_Kind, Y.Name_Length, Y.Reason_Length, Y.Fault));
      function CF is new Convert (F.N);
      function CC is new Convert (C.N);
      function BM (A : B.Real) return Result
      is (CF (F.Bend_Miter (A)));
      function BR (D, R, A, Fd : B.Real) return Result
      is (CF (F.Bend_Rounded (D, R, A, Fd)));
      function CS (D1, D2 : B.Real) return Result
      is (CC (C.Contraction_Sudden (D1, D2)));
      function CR (D1, D2, Rc : B.Real) return Result
      is (CC (C.Contraction_Rounded (D1, D2, Rc)));
      function CO (D1, D2, Angle, Fd : B.Real) return Result
      is (CC (C.Contraction_Conical (D1, D2, Angle, Fd)));
      function CB (D1, D2, L, Angle : B.Real) return Result
      is (CC (C.Contraction_Beveled (D1, D2, L, Angle)));
      function Call (R : Row) return Result;
      function Call (R : Row) return Result is
         A : constant B.Real := Input (R.Args (1));
         function Arg (I : Positive) return B.Real
         is (Input (R.Args (I)));
      begin
         if R.Function_Name = "change_k_basis" then
            return Change_K_Basis (A, Arg (2), Arg (3));
         elsif R.Function_Name = "pressure_drop" then
            return Pressure_Drop (A, Arg (2), Arg (3));
         elsif R.Function_Name = "k_from_pressure_drop" then
            return K_From_Pressure_Drop (A, Arg (2), Arg (3));
         elsif R.Function_Name = "bend_miter" then
            return BM (A);
         elsif R.Function_Name = "bend_rounded" then
            return BR (A, Arg (2), Arg (3), Arg (4));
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
         Y : constant Result := Call (R);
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
         Assert (Report = (54, 5, 47), "bevel counts");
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
      --  Given invalid inputs, when fittings run, then Rust error text wins.
      procedure Fitting_Errors is
         Overflow : constant String := "no value: " & No_Value_Reason;
         Nan      : constant B.Real := Input ((Kind => Not_A_Number));
         Inf      : constant B.Real := Input ((Kind => Positive_Infinity));
      begin
         Fault
           (BR (0.0, 0.0, 0.0, -1.0), "invalid input d: " & Positive_Reason);
         Fault
           (BR (1.0, 0.0, 0.0, -1.0), "invalid input rc: " & Positive_Reason);
         Fault
           (BR (1.0, 1.5, 0.0, -1.0), "invalid input angle: " & Angle_Reason);
         Fault
           (BR (1.0, 1.5, 90.0, -1.0),
            "invalid input fd: " & Nonnegative_Reason);
         Fault (BM (Nan), "invalid input angle: " & Angle_Reason);
         Fault (BM (Inf), "invalid input angle: " & Angle_Reason);
         Fault (BM (0.0), "invalid input angle: " & Angle_Reason);
         Fault (BM (181.0), "invalid input angle: " & Angle_Reason);
         Fault (CS (0.0, 0.0), "invalid input d2: " & Positive_Reason);
         Fault (CS (0.0, 1.0), "invalid input d1: " & Positive_Reason);
         Fault
           (CS (1.0, 2.0),
            "invalid input d2: must not be larger than the other diameter");
         Fault
           (CR (1.0, 0.5, -1.0), "invalid input rc: " & Nonnegative_Reason);
         Fault
           (CR (1.0, 0.5, 0.75),
            "invalid input rc: rc / d2 must be at most 1");
         Fault
           (CO (1.0, 0.5, 0.0, -1.0), "invalid input angle: " & Angle_Reason);
         Fault
           (CO (1.0, 0.5, 181.0, 0.0), "invalid input angle: " & Angle_Reason);
         Fault
           (CO (1.0, 0.5, 90.0, -1.0),
            "invalid input fd: " & Nonnegative_Reason);
         Fault
           (CB (1.0, 1.0, -1.0, 0.0),
            "invalid input l: " & Nonnegative_Reason);
         Fault
           (CB (1.0, 1.0, 0.0, 180.0),
            "invalid input angle: "
            & "must be finite, greater than 0 and below 180");
         Assert
           (Value (CB (1.0, 1.0, 0.0, 30.0)) = Zero,
            "equal bevel after valid inputs");
         Fault (BR (1.0, B.Real'Model_Small, 180.0, 0.02), Overflow);
         Fault (CB (1.0, 0.5, Max, 90.0), Overflow);
      end Fitting_Errors;
      --  Given representable limits, when called, then scaling and zeros hold.
      --  f32 properties use at most 16 epsilon relative, except the miter
      --  decimal approximation, which uses 4 epsilon relative.
      procedure Fitting_Limits is
         Betas  : constant array (1 .. 4) of B.Real :=
           [0.2, 0.5, 0.8, One - Two**(-20)];
         Angles : constant array (1 .. 3) of B.Real := [10.0, 90.0, 170.0];
         type Geometries is array (1 .. 3, 1 .. 4) of B.Real;
         Data   : constant Geometries :=
           [[1.0, 1.5, 90.0, 0.02],
            [0.5, 2.0, 45.0, 0.0],
            [1.0, 4.0, 180.0, 0.015]];
         S, Y   : B.Real;
      begin
         for Beta of Betas loop
            S := Value (CS (1.0, Beta));
            Close (Value (CR (1.0, Beta, 0.0)), S, 16.0);
            Close (Value (CO (1.0, Beta, 180.0, 0.0)), S, 16.0);
            for Angle of Angles loop
               Close (Value (CB (1.0, Beta, 0.0, Angle)), S, 8.0);
               Assert
                 (Value (CB (1.0, 1.0, 1.0, Angle)) = Zero,
                  "equal bevel with nonzero length");
            end loop;
         end loop;
         for I in Data'Range (1) loop
            Y :=
              Value (BR (Data (I, 1), Data (I, 2), Data (I, 3), Data (I, 4)));
            Assert
              (Y
               = Value
                   (BR
                      (Two * Data (I, 1),
                       Two * Data (I, 2),
                       Data (I, 3),
                       Data (I, 4))),
               "rounded bend scale is exact");
         end loop;
      end Fitting_Limits;
      procedure Close (A, D : B.Real);
      procedure Close (A, D : B.Real) is
      begin
         Close (A, D, 16.0);
      end Close;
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
         Overflow                       : constant Result :=
           BR (1.0, 1.5, 90.0, Max);
         Finite_Power                   : constant Result :=
           BR (1.0, Max, 180.0, 0.0);
      begin
         Fault
           (BR (0.0, 0.0, 0.0, -1.0), "invalid input d: " & Positive_Reason);
         Fault (CS (0.0, 0.0), "invalid input d2: " & Positive_Reason);
         Assert
           (not Overflow.Success and then Overflow.Fault.Kind = No_Value,
            "bend overflow");
         Close (Value (Finite_Power), From_F64 (0.10));

         Assert
           (abs (Value (BM (90.0)) - From_F64 (1.2020815))
            / From_F64 (1.2020815)
            <= (if Mantissa_Digits = 53
                then From_F64 (1.0e-7)
                else From_F64 (4.0) * Epsilon),
            "miter at 90");
         for A of Angles loop
            R := Value (BR (1.0, 1.5, A, 0.02));
            M := Value (BM (A));
            Assert (R > Prev_R and M > Prev_M, "bend angle rise");
            Prev_R := R;
            Prev_M := M;
            Close
              (Value (BR (1.0, 1.5, A, 0.0)),
               From_F64 (0.10) * Sin (A * Pi / From_F64 (360.0)),
               From_F64 (8.0));
            Assert (R = Value (BR (2.0, 3.0, A, 0.02)), "bend scale");
         end loop;
         for Beta of Betas loop
            S := Value (CS (1.0, Beta));
            K := Value (CB (1.0, Beta, 0.05 * Beta, 30.0));
            Assert (Prev_C < Zero or S < Prev_C, "sudden beta fall");
            Assert (Prev_B < Zero or K < Prev_B, "bevel beta fall");
            Prev_C := S;
            Prev_B := K;
            Close (Value (CR (1.0, Beta, 0.0)), S);
            Close (Value (CO (1.0, Beta, 180.0, 0.0)), S);
            Close (Value (CB (2.0, 2.0 * Beta, 0.1 * Beta, 30.0)), K, 4.0);
            for A of Angles loop
               if A < From_F64 (180.0) then
                  Close (Value (CB (1.0, Beta, 0.0, A)), S, 8.0);
               end if;
            end loop;
         end loop;
         Assert
           (abs (Value (CS (1.0, From_F64 (1.0e-6))) - From_F64 (0.5700))
            < From_F64 (1.0e-5),
            "sharp limit");
         Assert (Value (CS (1.0, 1.0)) = Zero, "equal sudden");
         Assert
           (Value (CR (2.5, 2.5, 0.0)) = Zero
            and Value (CR (2.5, 2.5, 2.5)) = Zero,
            "equal rounded");
         for F of Factors loop
            Assert
              (Value (CO (1.0, 1.0, 30.0, F)) = Zero
               and Value (CO (0.4, 0.4, 180.0, F)) = Zero,
               "equal cone");
         end loop;
      end Fitting_Properties;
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
   end Properties;
   procedure Fittings (T : in out Test) is
      pragma Unreferenced (T);
   begin
      Single.Fitting_Limits;
      Double.Fitting_Limits;
      Single.Fitting_Errors;
      Double.Fitting_Errors;
      Single.Fitting_Properties;
      Double.Fitting_Properties;
   end Fittings;
   package Caller is new AUnit.Test_Caller (Test);
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      S.Add_Test
        (Caller.Create ("basis and fittings replay f32", Replay_32'Access));
      S.Add_Test
        (Caller.Create ("basis and fittings replay f64", Replay_64'Access));
      S.Add_Test (Caller.Create ("basis properties", Properties'Access));
      S.Add_Test
        (Caller.Create ("fittings properties and errors", Fittings'Access));
      return S;
   end Suite;
end Basis_Tests;
