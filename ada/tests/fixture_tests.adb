with Ada.Exceptions;
with Ada.Strings.Unbounded;
with AUnit.Assertions;
with Fixture_Support;
with Ricemath_Fluid_Fittings;

package body Fixture_Tests is
   use AUnit.Assertions;
   use Fixture_Support;
   use Ada.Strings.Unbounded;

   --  Given both fixture files, reading gives the Go reader's row counts.
   procedure Reader (T : in out Test) is
      pragma Unreferenced (T);
      Count : Natural := 0;
      procedure Visit (R : Row);
      procedure Visit (R : Row) is
      begin
         Count := Count + 1;
         Assert (R.Line > 1, "physical line retained");
      end Visit;
   begin
      Read ("tests/fixtures/values.tsv", Visit'Access);
      Assert (Count = 2905, "double row count differs from Go");
      Count := 0;
      Read ("tests/fixtures/values_f32.tsv", Visit'Access);
      Assert (Count = 2857, "single row count differs from Go");
      Assert (Number ("nan", 1).Kind = Not_A_Number, "NaN");
      Assert (Number ("inf", 1).Kind = Positive_Infinity, "inf");
      Assert (Number ("-inf", 1).Kind = Negative_Infinity, "-inf");
      Assert (Number ("-", 1).Kind = Absent, "absent");
   end Reader;

   --  Given a bad row, parsing fails and identifies its physical line.
   procedure Bad_Rows (T : in out Test) is
      pragma Unreferenced (T);
      procedure Reject (Text : String);
      procedure Reject (Text : String) is
         R : Row;
      begin
         R := Parse (Text, 42);
         Assert (False, "accepted malformed row at" & R.Line'Image);
      exception
         when E : Fixture_Error =>
            Assert
              (Ada.Exceptions.Exception_Message (E)'Length >= 7
               and then Ada.Exceptions.Exception_Message (E) (1 .. 7)
                        = "line 42",
               "missing line number");
      end Reject;
   begin
      Reject ("bad");
      Reject ("a" & ASCII.HT & "b");
      Reject ("function" & ASCII.HT & "bad" & ASCII.HT & "-");
   end Bad_Rows;

   generic
      with package N is new Ricemath_Fluid_Fittings.Numerics (<>);
   procedure Check_Math;

   procedure Check_Math is
      use N;
      Tiny : constant Real := Epsilon / Two;
   begin
      Assert (Sqrt (4.0) = 2.0, "sqrt");
      Assert (Powf (2.0, 10.0) = 1024.0, "pow");
      Assert (Ln (One) = Zero and Exp (Zero) = One, "log and exp");
      Assert (Exp_M1 (Zero) = Zero and Ln_1p (Zero) = Zero, "zero");
      Assert (Sin (Zero) = Zero and Cos (Zero) = One, "sin and cos");
      Assert (Tan (Zero) = Zero and Absolute (-2.5) = 2.5, "tan and abs");
      Assert (Is_Finite (Max) and Is_Finite (Zero), "finite");
      Assert (Exp_M1 (Tiny) = Tiny, "small expm1 retains bits");
      Assert (Ln_1p (Tiny) = Tiny, "small log1p retains bits");
      Assert
        (abs (Ln_1p (0.5) - Ln (1.5)) <= 16.0 * Epsilon,
         "log1p outside series");
      Assert
        (abs (Exp_M1 (-0.5) - (Exp (-0.5) - One)) <= 16.0 * Epsilon,
         "expm1 outside series");
   end Check_Math;

   --  Given both real types, helpers agree with the Go helper test values.
   procedure Math (T : in out Test) is
      pragma Unreferenced (T);
      procedure Single is new Check_Math (Ricemath_Fluid_Fittings.Float_32);
      procedure Double is new Check_Math (Ricemath_Fluid_Fittings.Float_64);
   begin
      Single;
      Double;
   end Math;

   --  Given replay bounds, correct values pass and perturbed values fail.
   procedure Replay_Guards (T : in out Test) is
      pragma Unreferenced (T);
      State : Replay_State;
      Count : Natural := 0;
      procedure Visit (R : Row);
      procedure Visit (R : Row) is
      begin
         if R.Error_Text = "-" then
            Check (R, R.Oracle, 2.0**(-52), State);
            Count := Count + 1;
         end if;
      end Visit;
   begin
      Read ("tests/fixtures/values.tsv", Visit'Access);
      Assert (Count > 0, "no numerical rows replayed");
   end Replay_Guards;
end Fixture_Tests;
