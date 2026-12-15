with Ada.Exceptions;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with AUnit.Assertions;
with Fixture_Support;
with Ricemath_Fluid_Fittings;

package body Fixture_Tests
  with SPARK_Mode => Off
is
   --  Tests compare host floating-point values and read fixture files.
   use AUnit.Assertions;
   use Fixture_Support;
   use Ada.Strings.Unbounded;

   --  Given each fixture, reading gives the Go reader's row count.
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

   --  Given malformed rows, parsing reports the physical line.
   procedure Bad_Rows (T : in out Test) is
      pragma Unreferenced (T);
      procedure Reject (Text : String);
      procedure Reject (Text : String) is
         R : Row;
      begin
         R := Parse (Text, 42);
         Assert (False, "accepted bad row" & R.Line'Image);
      exception
         when E : Fixture_Error =>
            Assert
              (Ada.Strings.Fixed.Index
                 (Ada.Exceptions.Exception_Message (E), "line 42:")
               = 1,
               "missing line number");
      end Reject;
      procedure Visit (R : Row);
      procedure Visit (R : Row) is
         Text : Unbounded_String := R.Function_Name;
      begin
         --  Build malformed fields from a real row, not fixture values.
         for I in 1 .. 14 loop
            Append (Text, ASCII.HT & "?");
         end loop;
         Reject (To_String (Text));
      end Visit;
   begin
      Reject ("");
      Reject ("bad");
      Read ("tests/fixtures/values.tsv", Visit'Access);
   end Bad_Rows;

   generic
      with package N is new Ricemath_Fluid_Fittings.Numerics (<>);
   procedure Check_Math;
   procedure Check_Math is
      use N;
   begin
      Assert (Sqrt (4.0) = 2.0 and Powf (2.0, 10.0) = 1024.0, "roots");
      Assert (Ln (One) = Zero and Exp (Zero) = One, "log and exp");
      Assert (Sin (Zero) = Zero and Cos (Zero) = One, "sin and cos");
      Assert (Tan (Zero) = Zero and Absolute (-2.5) = 2.5, "tan and abs");
      Assert (From_F64 (0.5) = Half and To_F64 (Half) = 0.5, "conversion");
      Assert (Is_Finite (Max) and Is_Finite (Zero), "finite");
      Assert (Exp_M1 (Epsilon / Two) = Epsilon / Two, "tiny expm1");
      Assert (Ln_1p (Epsilon / Two) = Epsilon / Two, "tiny log1p");
      Assert (abs (Ln_1p (0.5) - Ln (1.5)) <= 16.0 * Epsilon, "log1p");
      Assert
        (abs (Exp_M1 (-0.5) - Exp (-0.5) + One) <= 16.0 * Epsilon, "expm1");
   end Check_Math;
   procedure Math (T : in out Test) is
      pragma Unreferenced (T);
      procedure Single is new Check_Math (Ricemath_Fluid_Fittings.Float_32);
      procedure Double is new Check_Math (Ricemath_Fluid_Fittings.Float_64);
   begin
      Single;
      Double;
   end Math;

   --  Given replay bounds, valid rows pass and corrupt rows fail.
   procedure Replay_Guards (T : in out Test) is
      pragma Unreferenced (T);
      State   : Replay_State;
      Corrupt : Boolean := False;
      procedure Evaluate
        (R : Row; Value : out Long_Float; Error_Text : out Unbounded_String);
      procedure Evaluate
        (R : Row; Value : out Long_Float; Error_Text : out Unbounded_String) is
      begin
         Value := R.Oracle;
         Error_Text := R.Error_Text;
         if Corrupt then
            Error_Text := To_Unbounded_String ("InvalidInput:wrong");
         end if;
      end Evaluate;
      procedure Run is new Replay (Ricemath_Fluid_Fittings.Float_64, Evaluate);
      Report  : Replay_Report;
      procedure Visit (R : Row);
      procedure Visit (R : Row) is
      begin
         if R.Error_Text = "-" then
            Check (R, R.Oracle, 2.0**(-52), State);
            begin
               Check
                 (R,
                  R.Oracle + Long_Float'Max (1.0, abs R.Oracle),
                  2.0**(-52),
                  State);
               Assert (False, "accepted broken route O");
            exception
               when Fixture_Error =>
                  null;
            end;
         end if;
      end Visit;
   begin
      Read ("tests/fixtures/values.tsv", Visit'Access);
      Run ("tests/fixtures/values.tsv", "cv_to_kv", Report);
      Assert (Report.Error_Rows > 0 and Report.X_Rows > 0, "replay counts");
      Corrupt := True;
      begin
         Run ("tests/fixtures/values.tsv", "cv_to_kv", Report);
         Assert (False, "accepted wrong error");
      exception
         when Fixture_Error =>
            null;
      end;
   end Replay_Guards;
end Fixture_Tests;
