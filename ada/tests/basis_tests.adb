with Ricemath_Fluid_Fittings.Expansion;
with Ricemath_Fluid_Fittings.Nozzle;
with Ricemath_Fluid_Fittings.Orifice_Plate;
with Ada.Unchecked_Conversion;
with Interfaces;
with Ricemath_Fluid_Fittings.Diffuser;
with Ricemath_Fluid_Fittings.Entrance;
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
      procedure Contraction_Properties;
      procedure Fitting_Errors;
      procedure Entrance_Diffuser_Properties;
      procedure Expansion_Nozzle_Properties;
      procedure Orifice_Properties;
   end Cases;

   package body Cases is
      use B;
      use N;
      subtype Num is B.Real;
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
               raise Fixture_Error with "missing basis argument";
         end case;
         if Num'Machine_Mantissa = 24 then
            return Num (Bits_32 (U32));
         end if;
         return Num (Bits_64 (U64));
      end Input;

      package F is new Bend (Num);
      package C is new Contraction (Num);
      package D is new Diffuser (Num);
      package E is new Entrance (Num);
      package X is new Expansion (Num);
      package Z is new Nozzle (Num);
      package O is new Orifice_Plate (Num);
      generic
         with package Source is new Numerics (Num);
      function Convert (Y : Source.Result) return Result;
      function Convert (Y : Source.Result) return Result
      is (if Y.Success
          then (True, No_Value, 0, 0, Y.Value)
          else (False, Y.Fault_Kind, Y.Name_Length, Y.Reason_Length, Y.Fault));
      function CF is new Convert (F.N);
      function CC is new Convert (C.N);
      function CD is new Convert (D.N);
      function CE is new Convert (E.N);
      function CX is new Convert (X.N);
      function CZ is new Convert (Z.N);
      function CQ is new Convert (O.N);
      function Call_Orifice (R : Row) return Result;
      function Call_Orifice (R : Row) return Result is
         A    : constant Num := Input (R.Args (1));
         function Arg (I : Positive) return Num
         is (Input (R.Args (I)));
         Name : constant String := To_String (R.Function_Name);
      begin
         if Name = "orifice_coefficient" then
            --  The fourth fixture input is the tap code 0, 1 or 2.
            return
              CQ
                (O.Orifice_Coefficient
                   (A,
                    Arg (2),
                    Arg (3),
                    Taps'Val (Integer (R.Args (4).Value))));
         elsif Name = "orifice_expansibility" then
            return
              CQ
                (O.Orifice_Expansibility
                   (A, Arg (2), Arg (3), Arg (4), Arg (5)));
         elsif Name = "orifice_pressure_loss" then
            return CQ (O.Orifice_Pressure_Loss (A, Arg (2), Arg (3), Arg (4)));
         elsif Name = "orifice_loss_coefficient" then
            return CQ (O.Orifice_Loss_Coefficient (A, Arg (2), Arg (3)));
         elsif Name = "orifice_quarter_circle_coefficient" then
            return CQ (O.Orifice_Quarter_Circle_Coefficient (A, Arg (2)));
         elsif Name = "orifice_coefficient_from_loss" then
            return CQ (O.Orifice_Coefficient_From_Loss (A, Arg (2), Arg (3)));
         end if;
         raise Fixture_Error with "unknown orifice function";
      end Call_Orifice;
      function BM (A : Num) return Result
      is (CF (F.Bend_Miter (A)));
      function BR (D, R, A, Fd : Num) return Result
      is (CF (F.Bend_Rounded (D, R, A, Fd)));
      function CS (D1, D2 : Num) return Result
      is (CC (C.Contraction_Sudden (D1, D2)));
      function CR (D1, D2, Rc : Num) return Result
      is (CC (C.Contraction_Rounded (D1, D2, Rc)));
      function CO (D1, D2, Angle, Fd : Num) return Result
      is (CC (C.Contraction_Conical (D1, D2, Angle, Fd)));
      function CB (D1, D2, L, Angle : Num) return Result
      is (CC (C.Contraction_Beveled (D1, D2, L, Angle)));
      function Call_Expansion_Nozzle (R : Row) return Result;
      function Call_Expansion_Nozzle (R : Row) return Result is
         A : constant Num :=
           (if R.Args (1).Kind = Absent then Zero else Input (R.Args (1)));
         function Arg (I : Positive) return Num
         is (Input (R.Args (I)));
      begin
         if R.Function_Name = "expansion_sudden" then
            return CX (X.Expansion_Sudden (A, Arg (2)));
         elsif R.Function_Name = "isa_1932_nozzle_coefficient" then
            return CZ (Z.Isa_1932_Nozzle_Coefficient (A, Arg (2), Arg (3)));
         elsif R.Function_Name = "long_radius_nozzle_coefficient" then
            return CZ (Z.Long_Radius_Nozzle_Coefficient (A, Arg (2), Arg (3)));
         elsif R.Function_Name = "venturi_nozzle_coefficient" then
            return CZ (Z.Venturi_Nozzle_Coefficient (A, Arg (2)));
         elsif R.Function_Name = "nozzle_expansibility" then
            return
              CZ
                (Z.Nozzle_Expansibility
                   (A, Arg (2), Arg (3), Arg (4), Arg (5)));
         end if;
         raise Fixture_Error with "unknown nozzle function";
      end Call_Expansion_Nozzle;
      function Call (R : Row) return Result;
      function Call (R : Row) return Result is
         A : constant Num :=
           (if R.Args (1).Kind = Absent then Zero else Input (R.Args (1)));
         function Arg (I : Positive) return Num
         is (Input (R.Args (I)));
      begin
         if Head (R.Function_Name, 8) = "orifice_" then
            return Call_Orifice (R);
         elsif R.Function_Name = "expansion_sudden"
           or R.Function_Name = "isa_1932_nozzle_coefficient"
           or R.Function_Name = "long_radius_nozzle_coefficient"
           or R.Function_Name = "venturi_nozzle_coefficient"
           or R.Function_Name = "nozzle_expansibility"
         then
            return Call_Expansion_Nozzle (R);
         elsif R.Function_Name = "entrance_sharp" then
            return Checked (E.Entrance_Sharp);
         elsif R.Function_Name = "exit_normal" then
            return Checked (E.Exit_Normal);
         elsif R.Function_Name = "entrance_rounded" then
            return CE (E.Entrance_Rounded (A, Arg (2)));
         elsif R.Function_Name = "entrance_angled" then
            return CE (E.Entrance_Angled (A));
         elsif R.Function_Name = "entrance_beveled" then
            return CE (E.Entrance_Beveled (A, Arg (2), Arg (3)));
         elsif R.Function_Name = "entrance_beveled_orifice" then
            return
              CE (E.Entrance_Beveled_Orifice (A, Arg (2), Arg (3), Arg (4)));
         elsif R.Function_Name = "entrance_distance" then
            return CE (E.Entrance_Distance (A, Arg (2)));
         elsif R.Function_Name = "diffuser_conical" then
            return CD (D.Diffuser_Conical (A, Arg (2), Arg (3), Arg (4)));
         elsif R.Function_Name = "diffuser_curved" then
            return CD (D.Diffuser_Curved (A, Arg (2), Arg (3)));
         elsif R.Function_Name = "diffuser_pipe_reducer" then
            return
              CD
                (D.Diffuser_Pipe_Reducer
                   (A, Arg (2), Arg (3), Arg (4), Arg (5)));
         elsif R.Function_Name = "change_k_basis" then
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
            return CS (A, Arg (2));
         elsif R.Function_Name = "contraction_rounded" then
            return CR (A, Arg (2), Arg (3));
         elsif R.Function_Name = "contraction_conical" then
            return CO (A, Arg (2), Arg (3), Arg (4));
         end if;
         return CB (A, Arg (2), Arg (3), Arg (4));
      end Call;
      procedure Evaluate
        (R : Row; Value : out Num; Error_Text : out Unbounded_String);
      procedure Evaluate
        (R : Row; Value : out Num; Error_Text : out Unbounded_String)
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

      procedure Replay_All (Path : String) is
         procedure Check
           (Name : String; Expected : Replay_Report; File : String := Path);
         procedure Check
           (Name : String; Expected : Replay_Report; File : String := Path)
         is
            Report : Replay_Report;
         begin
            Replay_One (File, Name, Report);
            if not Fixture_Support.Withdrawn (Name) then
               Assert (Report = Expected, Name & " replay counts");
            end if;
         end Check;
         procedure Check_Expansion_Nozzle;
         procedure Check_Expansion_Nozzle is
         begin
            --  Given fixture rows, when replayed, then O/X/P and errors pass.
            Check
              ("expansion_sudden",
               (if Num'Machine_Mantissa = 24
                then (41, 11, 30)
                else (44, 11, 32)));
            Check ("isa_1932_nozzle_coefficient", (64, 16, 48));
            Check ("long_radius_nozzle_coefficient", (63, 15, 48));
            Check ("venturi_nozzle_coefficient", (26, 11, 15));
            Check
              ("nozzle_expansibility",
               (if Num'Machine_Mantissa = 24
                then (81, 27, 54)
                else (90, 27, 54)));
         end Check_Expansion_Nozzle;
         --  Given orifice fixture rows, when replayed, then all rows pass.
         procedure Check_Orifice (Name : String; Data : String := "");
         procedure Check_Orifice (Name : String; Data : String := "") is
            Report : Replay_Report;
         begin
            Replay_One
              ((if Data = ""
                then Path
                else
                  "tests/data/orifice_more"
                  & (if Num'Machine_Mantissa = 24 then "_f32" else "")
                  & ".tsv"),
               Name,
               Report);
            if not Fixture_Support.Withdrawn (Name) then
               Assert (Report.Rows > 10 and Report.Error_Rows > 0, Name);
            end if;
         end Check_Orifice;
      begin
         Check_Orifice ("orifice_coefficient");
         Check_Orifice ("orifice_expansibility");
         Check_Orifice ("orifice_pressure_loss");
         Check_Orifice ("orifice_loss_coefficient");
         Check_Orifice ("orifice_quarter_circle_coefficient", "more");
         Check_Orifice ("orifice_coefficient_from_loss", "more");
         Check_Expansion_Nozzle;
         Check ("entrance_sharp", (1, 0, 1));
         Check ("exit_normal", (1, 0, 1));
         Check ("entrance_rounded", (35, 9, 26));
         Check ("entrance_angled", (14, 6, 8));
         Check ("entrance_beveled", (127, 15, 112));
         Check ("entrance_distance", (29, 9, 20));
         Check
           ("diffuser_conical",
            (if Num'Machine_Mantissa = 24
             then (197, 21, 176)
             else (219, 21, 198)));
         declare
            Suffix : constant String :=
              (if Num'Machine_Mantissa = 24 then "_f32.tsv" else ".tsv");
         begin
            Check
              ("entrance_beveled_orifice",
               (66, 6, 60),
               "tests/data/entrance_orifice" & Suffix);
            Check
              ("diffuser_curved",
               (28, 4, 0),
               "tests/data/diffuser_more" & Suffix);
            Check
              ("diffuser_pipe_reducer",
               (16, 4, 0),
               "tests/data/diffuser_more" & Suffix);
         end;
         Check ("change_k_basis", (62, 14, 48));
         Check ("pressure_drop", (36, 12, 24));
         Check ("k_from_pressure_drop", (32, 14, 0));
         Check ("bend_rounded", (213, 21, 192));
         Check ("bend_miter", (16, 6, 10));
         Check
           ("contraction_sudden",
            (if Num'Machine_Mantissa = 24
             then (31, 11, 20)
             else (33, 11, 21)));
         Check ("contraction_rounded", (65, 16, 49));
         Check ("contraction_conical", (117, 21, 96));
         Check
           ("contraction_beveled",
            (54, 5, 47),
            "tests/data/contraction_beveled"
            & (if Num'Machine_Mantissa = 24 then "_f32" else "")
            & ".tsv");
      end Replay_All;

      function Value (Y : Result) return Num
      is (Y.Value);
      procedure Close (A, C : Num; K : Num := 16.0);
      procedure Close (A, C : Num; K : Num := 16.0) is
      begin
         Assert (abs (A - C) <= K * Epsilon * abs C, "property bound");
      end Close;
      procedure Check_Properties is
         type Triples is
           array (Positive range <>, Positive range <>) of Long_Float;
         Basis_Data                     : constant Triples (1 .. 3, 1 .. 3) :=
           [[0.5, 0.1, 0.05], [2.0, 0.025, 0.3], [12.0, 1.0, 1.25]];
         Inverse_Data                   : constant Triples (1 .. 3, 1 .. 3) :=
           [[0.3, 1.2, 15.0], [4.0, 998.2, -0.4], [1.0e-3, 850.0, 3.0]];
         K1, D1, D2, K2, V2, Rho, V, Dp : Num;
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
         Assert (Display (Y.Fault) = Text, "wrong error: " & Text);
      end Fault;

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
         Fault (K_From_Pressure_Drop (One, One, Num'Model_Small), Overflow);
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
      procedure Bad
        (Y : Result; Name : String; Reason : String := Positive_Reason);
      procedure Bad
        (Y : Result; Name : String; Reason : String := Positive_Reason) is
      begin
         Fault (Y, "invalid input " & Name & ": " & Reason);
      end Bad;
      procedure Fitting_Errors is
         Overflow : constant String := "no value: " & No_Value_Reason;
      begin
         Bad (BR (0.0, 0.0, 0.0, -1.0), "d");
         Bad (BR (1.0, 0.0, 0.0, -1.0), "rc");
         Bad (BR (1.0, 1.5, 0.0, -1.0), "angle", Angle_Reason);
         Bad (CS (0.0, 0.0), "d2");
         Bad (CO (1.0, 0.5, 0.0, -1.0), "angle", Angle_Reason);
         Bad (CB (1.0, 1.0, -1.0, 0.0), "l", Nonnegative_Reason);
         Fault
           (CB (1.0, 1.0, 0.0, 180.0),
            "invalid input angle: "
            & "must be finite, greater than 0 and below 180");
         Fault (BR (1.0, 1.5, 90.0, Max), Overflow);
         Close (Value (BR (1.0, Max, 180.0, 0.0)), From_F64 (0.10), 16.0);
         Fault (BR (1.0, Num'Model_Small, 180.0, 0.02), Overflow);
         Fault (CB (1.0, 0.5, Max, 90.0), Overflow);
      end Fitting_Errors;
      --  f32: 16 epsilon (miter: 4). Replay covers single-input Rust errors.
      procedure Fitting_Properties is
         Angles         : constant array (1 .. 5) of Num :=
           [10.0, 45.0, 90.0, 135.0, 180.0];
         Prev_R, Prev_M : Num := -One;
         R, M           : Num;
      begin
         Assert
           (abs (Value (BM (90.0)) - From_F64 (1.2020815))
            / From_F64 (1.2020815)
            <= (if Mantissa_Digits = 53
                then From_F64 (1.0e-7)
                else From_F64 (4.0) * Epsilon),
            "miter at 90");
         Assert
           (Value (BR (1.0, 1.5, 90.0, 0.02))
            = Value (BR (2.0, 3.0, 90.0, 0.02)),
            "bend scale");
         Assert
           (Value (BR (0.5, 2.0, 45.0, 0.0))
            = Value (BR (1.0, 4.0, 45.0, 0.0)),
            "frictionless scale");
         Assert
           (Value (BR (1.0, 4.0, 180.0, 0.015))
            = Value (BR (2.0, 8.0, 180.0, 0.015)),
            "half-turn scale");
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
         end loop;
      end Fitting_Properties;
      procedure Contraction_Properties is
         Angles         : constant array (1 .. 5) of Num :=
           [10.0, 45.0, 90.0, 135.0, 170.0];
         Betas          : constant array (1 .. 9) of Num :=
           [0.1, 0.2, 0.3, 0.5, 0.7, 0.8, 0.9, 0.99, One - Two**(-20)];
         Factors        : constant array (1 .. 4) of Num :=
           [0.0, 0.02, 1.0, 100.0];
         Prev_C, Prev_B : Num := -One;
         S, K           : Num;
      begin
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
               Close (Value (CB (1.0, Beta, 0.0, A)), S, 8.0);
               Assert (Value (CB (1.0, 1.0, 1.0, A)) = Zero, "equal bevel");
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
      end Contraction_Properties;
      procedure Entrance_Diffuser_Properties is
         Ratios : constant array (1 .. 5) of Num := [0.2, 0.4, 0.6, 0.8, 0.95];
         Angles : constant array (1 .. 5) of Num :=
           [0.0, 10.0, 45.0, 80.0, 90.0];
         Prev   : Num := Max;
      begin
         Assert
           (E.Entrance_Sharp = From_F64 (0.57) and E.Exit_Normal = One,
            "entrance constants");
         for B of Ratios loop
            Assert
              (D.Diffuser_Conical (B, 1.0, 10.0, 0.0).Value < Prev,
               "diffuser ratio fall");
            Prev := D.Diffuser_Conical (B, 1.0, 10.0, 0.0).Value;
            for A of Angles loop
               Close
                 (D.Diffuser_Curved (B, 1.0, A * B).Value,
                  D.Diffuser_Curved (2.0 * B, 2.0, 2.0 * A * B).Value,
                  4.0);
               Assert
                 (D.Diffuser_Conical (0.4, 0.4, A + 1.0, 0.02).Value = Zero,
                  "conical equal diameters");
            end loop;
            if B >= Half then
               Close
                 (D.Diffuser_Conical (B, 1.0, 180.0, 0.02).Value,
                  From_F64 (1.005) * ((One - B) * (One + B))**2);
            end if;
         end loop;
         Assert
           (D.Diffuser_Curved (0.5, 1.0, Max).Fault.Kind = No_Value,
            "curved overflow");
         Assert
           (E.Entrance_Beveled_Orifice (1.0, From_F64 (1.0e-30), Max, 45.0)
              .Fault
              .Kind
            = No_Value,
            "orifice overflow");
      end Entrance_Diffuser_Properties;
      procedure Expansion_Nozzle_Errors;
      procedure Expansion_Nozzle_Errors is
      begin
         Fault
           (CX (X.Expansion_Sudden (One, Input ((Kind => Not_A_Number)))),
            "invalid input d2: must be finite and greater than 0");
         Fault
           (CZ (Z.Isa_1932_Nozzle_Coefficient (Zero, Zero, Zero)),
            "invalid input d_o: must be finite and greater than 0");
         Fault
           (CX (X.Expansion_Sudden (Two, One)),
            "invalid input d1: must not be larger than the other diameter");
         Fault
           (CZ (Z.Isa_1932_Nozzle_Coefficient (One, One, Zero)),
            "invalid input d_o: must be smaller than the pipe diameter");
         Fault
           (CZ (Z.Long_Radius_Nozzle_Coefficient (One, Two, Zero)),
            "invalid input d_o: must not be larger than the other diameter");
         Fault
           (CZ (Z.Venturi_Nozzle_Coefficient (One, One)),
            "invalid input d_o: must be smaller than the pipe diameter");
         Fault
           (CZ (Z.Nozzle_Expansibility (One, Half, One, Half, One)),
            "invalid input kappa: must be finite and greater than 1");
         Fault
           (CZ (Z.Nozzle_Expansibility (One, Half, One, Two, One)),
            "invalid input p2: must not be larger than p1");
      end Expansion_Nozzle_Errors;
      --  Given valid inputs, when evaluated, then the Rust orifice tests hold.
      procedure Orifice_Properties is
         Previous : Num := One;
         Y, Back  : Num;
         Ratios   : constant array (1 .. 3) of Num := [0.99, 0.9, 0.8];
         Betas    : constant array (1 .. 3) of Num := [0.2, 0.5, 0.75];
         Cs       : constant array (1 .. 2) of Num := [0.6, 0.62];
         Betas_2  : constant array (1 .. 2) of Num := [0.3, 0.6];
         Cs_2     : constant array (1 .. 3) of Num := [0.6, 0.75, 1.0];
      begin
         Assert
           (O.Orifice_Expansibility (0.1, 0.05, 1.0e5, 1.0e5, 1.4).Value = One,
            "equal pressure");
         for Ratio of Ratios loop
            Y :=
              O.Orifice_Expansibility (0.1, 0.05, 1.0e5, Ratio * 1.0e5, 1.4)
                .Value;
            Assert (Y < Previous, "expansibility trend");
            Previous := Y;
         end loop;
         for Beta of Betas loop
            for C of Cs loop
               Y := O.Orifice_Pressure_Loss (0.1, Beta * 0.1, C, 1000.0).Value;
               Assert (Y >= Zero and Y <= 1000.0, "pressure loss bound");
            end loop;
         end loop;
         Assert
           (O.Orifice_Loss_Coefficient (0.1, 0.1, One).Value = Zero,
            "equal diameter loss");
         for Beta of Betas_2 loop
            for C of Cs_2 loop
               Y := O.Orifice_Loss_Coefficient (One, Beta, C).Value;
               Back := O.Orifice_Coefficient_From_Loss (One, Beta, Y).Value;
               Close (Back, C, 32.0);
            end loop;
         end loop;
         Fault
           (CQ (O.Orifice_Coefficient (One, One, 1.0e5, Corner)),
            "invalid input d_o: must be smaller than the pipe diameter");
         Fault
           (CQ (O.Orifice_Coefficient (One, Half, Zero, Flange)),
            "invalid input re_d: must be finite and greater than 0");
         Fault
           (CQ (O.Orifice_Expansibility (One, Half, One, Two, One)),
            "invalid input p2: must not be larger than the upstream pressure");
         Fault
           (CQ (O.Orifice_Pressure_Loss (One, Half, One, -One)),
            "invalid input dp: must be finite and at least 0");
         Close
           (O.Orifice_Quarter_Circle_Coefficient (One, Half).Value,
            From_F64
              (0.73823 + 0.5 * (0.3309 + 0.5 * (1.5084 * 0.5 - 1.16158))),
            4.0);
      end Orifice_Properties;
      --  Given valid inputs, when evaluated, then Rust properties hold.
      procedure Expansion_Nozzle_Properties is
         Diameters                : constant array (1 .. 6) of Num :=
           [0.3, 0.9, 0.999999, 0.5, 0.25, 0.8];
         Pressures                : constant array (1 .. 3) of Num :=
           [0.999, 0.9, 0.8];
         Reynolds                 : constant array (1 .. 4) of Num :=
           [2.0e4, 1.0e5, 1.0e6, 1.0e7];
         K, B2, Want, Current, D2 : Num;
         Previous                 : Num := One;
         Isa, Long_C              : Num := Zero;
      begin
         Assert
           (X.Expansion_Sudden (0.2, 0.2).Value = Zero
            and X.Expansion_Sudden (7.0, 7.0).Value = Zero,
            "equal expansion");
         Close (X.Expansion_Sudden (From_F64 (1.0e-9), One).Value, One, 4.0);
         for I in 1 .. 3 loop
            declare
               D1 : constant Num := Diameters (I);
            begin
               D2 := (if I = 1 then From_F64 (0.7) else One);
               K := X.Expansion_Sudden (D1, D2).Value;
               Close (X.Expansion_Sudden (8.0 * D1, 8.0 * D2).Value, K, Zero);
               Close
                 (X.Expansion_Sudden (D1 / 1024.0, D2 / 1024.0).Value,
                  K,
                  Zero);
            end;
         end loop;
         for I in 4 .. 6 loop
            declare
               D1 : constant Num := Diameters (I);
            begin
               K := X.Expansion_Sudden (D1, One).Value;
               B2 := D1 * D1;
               Want := (One / B2 - One) * (One / B2 - One);
               Close (Change_K_Basis (K, D1, One).Value, Want, 32.0);
            end;
         end loop;
         Assert
           (Z.Nozzle_Expansibility (0.1, 0.05, One, One, 1.4).Value = One,
            "equal pressures");
         for P of Pressures loop
            Current := Z.Nozzle_Expansibility (0.1, 0.05, One, P, 1.4).Value;
            Assert (Current > Zero and Current < Previous, "pressure fall");
            Previous := Current;
         end loop;
         if Num'Machine_Mantissa = 53 then
            Current :=
              Z.Nozzle_Expansibility
                (0.1, 0.05, One, From_F64 (1.0 - 1.0e-10), 1.4)
                .Value;
            Assert (abs (Current - One) <= From_F64 (1.0e-9), "near equal");
         end if;
         for Re of Reynolds loop
            Current := Z.Isa_1932_Nozzle_Coefficient (One, Half, Re).Value;
            Assert (Current > Isa, "ISA rises with Reynolds");
            Isa := Current;
            Current := Z.Long_Radius_Nozzle_Coefficient (One, Half, Re).Value;
            Assert (Current > Long_C, "long radius rises with Reynolds");
            Long_C := Current;
         end loop;
         Close
           (Z.Venturi_Nozzle_Coefficient (One, Half).Value,
            Z.Venturi_Nozzle_Coefficient (Two, One).Value,
            Zero);
         Expansion_Nozzle_Errors;
      end Expansion_Nozzle_Properties;
   end Cases;
   package Single is new Cases (Basis_Float_32);
   package Double is new Cases (Basis_Float_64);
   procedure Replay_Both (T : in out Test) is
      pragma Unreferenced (T);
   begin
      Single.Replay_All ("tests/fixtures/values_f32.tsv");
      Double.Replay_All ("tests/fixtures/values.tsv");
   end Replay_Both;
   procedure Properties (T : in out Test) is
      pragma Unreferenced (T);
   begin
      Single.Orifice_Properties;
      Double.Orifice_Properties;
      Single.Expansion_Nozzle_Properties;
      Double.Expansion_Nozzle_Properties;
      Single.Entrance_Diffuser_Properties;
      Double.Entrance_Diffuser_Properties;
      Single.Check_Properties;
      Double.Check_Properties;
      Single.Check_Errors;
      Double.Check_Errors;
      Single.Fitting_Errors;
      Double.Fitting_Errors;
      Single.Fitting_Properties;
      Double.Fitting_Properties;
      Single.Contraction_Properties;
      Double.Contraction_Properties;
   end Properties;
   package Caller is new AUnit.Test_Caller (Test);
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      S.Add_Test
        (Caller.Create
           ("basis and fittings replay f32 and f64", Replay_Both'Access));
      S.Add_Test
        (Caller.Create ("basis and fittings properties", Properties'Access));
      return S;
   end Suite;
end Basis_Tests;
