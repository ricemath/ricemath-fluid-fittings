with Ada.Strings.Unbounded;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with Interfaces;
with AUnit.Assertions;
with AUnit.Test_Caller;
with Fixture_Support;
with Ricemath_Fluid_Fittings.Bend;
with Ricemath_Fluid_Fittings.Contraction;
with Ricemath_Fluid_Fittings.Fittings_Float_32;
with Ricemath_Fluid_Fittings.Fittings_Float_64;

package body Fitting_Tests
  with SPARK_Mode => Off
is
   --  Tests use IEEE special values and host arithmetic.
   use AUnit.Assertions;
   use Ada.Strings.Unbounded;
   use Ricemath_Fluid_Fittings;
   use Fixture_Support;
   generic
      with package B is new Bend (<>);
      with package C is new Contraction (B.Real);
   package Cases is
      procedure Replay_All (Path, Beveled_Path : String);
      procedure Check_Properties;
      procedure Check_Errors;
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
               raise Fixture_Error with "missing fitting argument";
         end case;
         if B.Real'Machine_Mantissa = 24 then
            return B.Real (Bits_32 (U32));
         end if;
         return B.Real (Bits_64 (U64));
      end Input;

      function Convert (Y : C.N.Result) return Result;
      function Convert (Y : C.N.Result) return Result is
      begin
         if Y.Success then
            return (True, No_Value, 0, 0, Y.Value);
         end if;
         return (False, Y.Fault_Kind, Y.Name_Length, Y.Reason_Length, Y.Fault);
      end Convert;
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
            return Convert (C.Contraction_Sudden (A, Arg (2)));
         elsif R.Function_Name = "contraction_rounded" then
            return Convert (C.Contraction_Rounded (A, Arg (2), Arg (3)));
         elsif R.Function_Name = "contraction_conical" then
            return
              Convert (C.Contraction_Conical (A, Arg (2), Arg (3), Arg (4)));
         end if;
         return Convert (C.Contraction_Beveled (A, Arg (2), Arg (3), Arg (4)));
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
      procedure Replay_Beveled (Path : String);
      procedure Replay_Beveled (Path : String) is
         File                    : Ada.Text_IO.File_Type;
         Values, Errors, Crosses : Natural := 0;
         procedure Check (Line : String);
         procedure Check (Line : String) is
            Fields : array (1 .. 9) of Unbounded_String;
            First  : Positive := Line'First;
            Last   : Natural;
         begin
            for I in Fields'Range loop
               Last := Ada.Strings.Fixed.Index (Line, ASCII.HT & "", First);
               if Last = 0 then
                  Last := Line'Last + 1;
               end if;
               Fields (I) := To_Unbounded_String (Line (First .. Last - 1));
               First := Last + 1;
            end loop;
            declare
               R   : Row;
               V   : B.Real;
               Err : Unbounded_String;
               O   : constant Long_Float :=
                 (if Fields (6) = "-"
                  then Long_Float'Value (To_String (Fields (7)))
                  else 0.0);
            begin
               R.Function_Name := To_Unbounded_String ("contraction_beveled");
               for I in 1 .. 4 loop
                  R.Args (I) := Number (To_String (Fields (I + 1)), 1);
               end loop;
               Evaluate (R, V, Err);
               --  Match the Rust test's owner-approved equal-diameter rule.
               if R.Args (1).Value = 1.0
                 and R.Args (2).Value = 1.0
                 and R.Args (3).Value = 0.0
                 and R.Args (4).Value = 30.0
               then
                  Assert (Err = "-" and V = Zero, "equal bevel");
                  Values := Values + 1;
               elsif Fields (6) /= "-" then
                  Assert (Err = Fields (6), "bevel error name");
                  Errors := Errors + 1;
               else
                  Assert (Err = "-", "bevel success");
                  Assert
                    (abs (To_F64 (V) - O)
                     <= Long_Float'Value (To_String (Fields (8)))
                        * To_F64 (Epsilon)
                        * abs O,
                     "bevel oracle bound");
                  Values := Values + 1;
                  if Fields (9) /= "-" then
                     Assert
                       (abs (Long_Float'Value (To_String (Fields (9))) - O)
                        <= 1.0e-9 * abs O,
                        "bevel route X");
                     Crosses := Crosses + 1;
                  end if;
               end if;
            end;
         end Check;
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               Line : constant String := Ada.Text_IO.Get_Line (File);
            begin
               if Ada.Strings.Fixed.Index
                    (Line, "contraction_beveled" & ASCII.HT)
                 = 1
               then
                  Check (Line);
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         Assert (Values = 49 and Errors = 5 and Crosses > 0, "bevel counts");
      end Replay_Beveled;
      --  Given every fixture row, replay checks both precisions, O, X and P.
      procedure Replay_All (Path, Beveled_Path : String) is
         Report : Replay_Report;
      begin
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
         Replay_Beveled (Beveled_Path);
      end Replay_All;
      function Value (Y : Result) return B.Real;
      function Value (Y : Result) return B.Real is
      begin
         Assert (Y.Success, "expected value");
         return Y.Value;
      end Value;
      function CV (Y : C.N.Result) return B.Real
      is (Value (Convert (Y)));
      procedure Close (A, D : B.Real);
      procedure Close (A, D : B.Real) is
      begin
         Assert (abs (A - D) <= 16.0 * Epsilon * abs D, "property bound");
      end Close;
      --  Given valid geometries, limits, scaling and monotonicity match Rust.
      procedure Check_Properties is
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
      end Check_Properties;
      procedure Fault (Y : Result; Text : String);
      procedure Fault (Y : Result; Text : String) is
      begin
         Assert (not Y.Success, "expected error");
         Assert (Display (Y.Fault) = "invalid input " & Text, "error text");
      end Fault;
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
      procedure Check_Errors is
         Positive_Text : constant String :=
           ": must be finite and greater than 0";
      begin
         Check_Boundaries;
         Fault (Bend_Rounded (0.0, 0.0, 0.0, -1.0), "d" & Positive_Text);
         Fault (Bend_Rounded (1.0, 0.0, 0.0, -1.0), "rc" & Positive_Text);
         Fault
           (Convert (C.Contraction_Sudden (0.0, 0.0)), "d2" & Positive_Text);
         Fault
           (Convert (C.Contraction_Sudden (0.0, 1.0)), "d1" & Positive_Text);
         Fault
           (Convert (C.Contraction_Rounded (1.0, 0.5, 0.75)),
            "rc: rc / d2 must be at most 1");
         Fault
           (Convert (C.Contraction_Conical (1.0, 0.5, 30.0, -1.0)),
            "fd: must be finite and at least 0");
         Fault
           (Convert (C.Contraction_Beveled (1.0, 1.0, 0.0, 180.0)),
            "angle: must be finite, greater than 0 and below 180");
      end Check_Errors;
   end Cases;
   package Single is new
     Cases (Fittings_Float_32.Bends, Fittings_Float_32.Contractions);
   package Double is new
     Cases (Fittings_Float_64.Bends, Fittings_Float_64.Contractions);
   procedure Replay_32 (T : in out Test) is
      pragma Unreferenced (T);
   begin
      Single.Replay_All
        ("tests/fixtures/values_f32.tsv",
         "tests/data/contraction_beveled_f32.tsv");
   end Replay_32;
   procedure Replay_64 (T : in out Test) is
      pragma Unreferenced (T);
   begin
      Double.Replay_All
        ("tests/fixtures/values.tsv", "tests/data/contraction_beveled.tsv");
   end Replay_64;
   procedure Properties (T : in out Test) is
      pragma Unreferenced (T);
   begin
      Single.Check_Properties;
      Double.Check_Properties;
      Single.Check_Errors;
      Double.Check_Errors;
   end Properties;
   package Caller is new AUnit.Test_Caller (Test);
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      S.Add_Test (Caller.Create ("fittings replay f32", Replay_32'Access));
      S.Add_Test (Caller.Create ("fittings replay f64", Replay_64'Access));
      S.Add_Test (Caller.Create ("fittings properties", Properties'Access));
      return S;
   end Suite;
end Fitting_Tests;
