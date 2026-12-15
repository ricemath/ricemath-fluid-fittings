with Ada.Exceptions;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Fixture_Support;
with Ada.Command_Line;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Caller;
with AUnit.Test_Suites;
with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Test_Fixtures;
with Ricemath_Fluid_Fittings;

procedure Run_Tests is
   package Checks is
      type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
      procedure Version_Matches (T : in out Test);
      procedure Error_Text (T : in out Test);
      procedure Public_Data (T : in out Test);
      procedure Reader (T : in out Test);
      procedure Bad_Rows (T : in out Test);
      procedure Replay_Guards (T : in out Test);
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

      --  Given replay bounds, valid rows pass and corrupt rows fail.
      procedure Replay_Guards (T : in out Test) is
         pragma Unreferenced (T);
         State   : Replay_State;
         Corrupt : Boolean := False;
         procedure Evaluate
           (R          : Row;
            Value      : out Long_Float;
            Error_Text : out Unbounded_String);
         procedure Evaluate
           (R : Row; Value : out Long_Float; Error_Text : out Unbounded_String)
         is
         begin
            Value := R.Oracle;
            Error_Text := R.Error_Text;
            if Corrupt then
               Error_Text := To_Unbounded_String ("InvalidInput:wrong");
            end if;
         end Evaluate;
         procedure Run is new
           Replay (Ricemath_Fluid_Fittings.Float_64, Evaluate);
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
   end Checks;

   package body Checks is
      use AUnit.Assertions;
      use Fixture_Support;
      use Ada.Strings.Unbounded;
      use Ricemath_Fluid_Fittings;

      procedure Version_Matches (T : in out Test) is
         pragma Unreferenced (T);
         File : Ada.Text_IO.File_Type;
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               Line : constant String := Ada.Text_IO.Get_Line (File);
            begin
               if Line'Length >= 10 and then Line (1 .. 10) = "version = " then
                  Ada.Text_IO.Close (File);
                  Assert
                    (Line = "version = """ & Version & """",
                     "Version differs from Cargo.toml");
                  return;
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         Assert (False, "Cargo.toml has no version");
      end Version_Matches;

      procedure Error_Text (T : in out Test) is
         pragma Unreferenced (T);
         Invalid   : constant Error := (Invalid_Input, 1, 1, "r", "d");
         Overflow  : constant Error := (No_Value, 0, 1, "r");
         Iteration : constant Error := (No_Convergence, 0, 1, "r");
         Empty     : constant Error := (Invalid_Input, 0, 0, "", "");
      begin
         Assert (Display (Invalid) = "invalid input d: r", "invalid input");
         Assert (Display (Overflow) = "no value: r", "no value");
         Assert (Display (Iteration) = "no convergence: r", "no convergence");
         Assert (Display (Empty) = "invalid input : ", "empty strings");
      end Error_Text;

      generic
         with package N is new Numerics (<>);
      procedure Check_Constants
        (Digits_Count : Positive; Expected_Pi : N.Real);

      procedure Check_Constants (Digits_Count : Positive; Expected_Pi : N.Real)
      is
         use N;
      begin
         Assert
           (Zero = 0.0 and One = 1.0 and Two = 2.0 and Half = 0.5,
            "exact constants");
         Assert (Pi = Expected_Pi, "pi");
         Assert (Epsilon = 2.0**(1 - Mantissa_Digits), "epsilon");
         Assert (Max = Real'Last, "max");
         Assert (Mantissa_Digits = Digits_Count, "IEEE mantissa");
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
      end Check_Constants;

      procedure Public_Data (T : in out Test) is
         pragma Unreferenced (T);
         package F renames Ricemath_Fluid_Fittings.Float_32;
         package D renames Ricemath_Fluid_Fittings.Float_64;
         procedure Check_F is new Check_Constants (F);
         procedure Check_D is new Check_Constants (D);
         Single : constant F.Result :=
           (Success => True, Value => 0.5, others => <>);
         Double : constant D.Result :=
           (Success => True, Value => 0.5, others => <>);
         Failed : constant D.Result :=
           (False, No_Value, 0, 1, (No_Value, 0, 1, "r"));
      begin
         Check_F (24, Float (Long_Float'(3.141592653589793)));
         Check_D (53, 3.141592653589793);
         Assert (Long_Float (Single.Value) = Double.Value, "result value");
         Assert (Display (Failed.Fault) = "no value: r", "result fault");
         for Tap in Taps loop
            Assert (Meter'(Orifice, Tap).Arrangement = Tap, "orifice taps");
         end loop;
         Assert (Meter_Kind'Pos (Venturi_Nozzle) = 3, "meter kinds");
         Assert
           (Display (Batch_Error'(Length_Mismatch, 12, 0))
            = "slice length 0 differs from 12",
            "batch length");
      end Public_Data;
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

      --  Given replay bounds, valid rows pass and corrupt rows fail.
      procedure Replay_Guards (T : in out Test) is
         pragma Unreferenced (T);
         State   : Replay_State;
         Corrupt : Boolean := False;
         procedure Evaluate
           (R          : Row;
            Value      : out Long_Float;
            Error_Text : out Unbounded_String);
         procedure Evaluate
           (R : Row; Value : out Long_Float; Error_Text : out Unbounded_String)
         is
         begin
            Value := R.Oracle;
            Error_Text := R.Error_Text;
            if Corrupt then
               Error_Text := To_Unbounded_String ("InvalidInput:wrong");
            end if;
         end Evaluate;
         procedure Run is new
           Replay (Ricemath_Fluid_Fittings.Float_64, Evaluate);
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
   end Checks;

   package Caller is new AUnit.Test_Caller (Checks.Test);

   function Suite return AUnit.Test_Suites.Access_Test_Suite;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test
        (Caller.Create ("version", Checks.Version_Matches'Access));
      Result.Add_Test (Caller.Create ("error text", Checks.Error_Text'Access));
      Result.Add_Test
        (Caller.Create ("public data", Checks.Public_Data'Access));
      Result.Add_Test (Caller.Create ("fixture reader", Checks.Reader'Access));
      Result.Add_Test (Caller.Create ("bad rows", Checks.Bad_Rows'Access));
      Result.Add_Test
        (Caller.Create ("replay guards", Checks.Replay_Guards'Access));
      return Result;
   end Suite;

   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
   use type AUnit.Status;
begin
   if Run (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Run_Tests;
