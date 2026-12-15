with Ada.Command_Line;
with Ada.Exceptions;
with Ada.Strings.Fixed;
with Fixtures;
with Replay;
with Interfaces;
with Ada.Unchecked_Conversion;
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
      procedure Reader_Errors (T : in out Test);
      procedure Replay_Values (T : in out Test);
   end Checks;

   package body Checks is
      use AUnit.Assertions;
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

      procedure Reader_Errors (T : in out Test) is
         pragma Unreferenced (T);
         use Fixtures;
         Data : constant Table :=
           Parse ("a" & ASCII.HT & "b" & ASCII.LF & ASCII.HT & "-");
         function Bits is new
           Ada.Unchecked_Conversion (Long_Float, Interfaces.Unsigned_64);
         use type Interfaces.Unsigned_64;
      begin
         Assert (Data.Rows.First_Element.Values.First_Element = "", "empty");
         Assert (not Number ("-").Present, "absent");
         Assert (Number ("1e-3").Value = 0.001, "exponent");
         Assert
           (Bits (Number ("-0.0").Value) = 16#8000_0000_0000_0000#,
            "signed zero");
         Assert
           (Bits (Number ("inf").Value) = 16#7ff0_0000_0000_0000#, "infinity");
         Assert
           (Bits (Number ("-inf").Value) = 16#fff0_0000_0000_0000#,
            "negative infinity");
         Assert (not Is_Finite (Number ("NaN").Value), "NaN");
         declare
            Bad : constant Table := Parse ("a" & ASCII.LF & "1" & ASCII.HT);
         begin
            Assert (Bad.Rows.Is_Empty, "bad row accepted");
            Assert (False, "bad row accepted");
         end;
      exception
         when E : Fixture_Error =>
            Assert
              (Ada.Strings.Fixed.Index
                 (Ada.Exceptions.Exception_Message (E), "line 2")
               > 0,
               "physical line number");
      end Reader_Errors;

      generic
         with package N is new Numerics (<>);
      procedure Check_Replay (Path : String; Expected : Natural);

      procedure Check_Replay (Path : String; Expected : Natural) is
         package R is new Replay (N);
         Data  : constant Fixtures.Table := Fixtures.Read (Path);
         Wrong : Boolean := False;
         function One (Args : R.Arguments) return N.Result;
         function One (Args : R.Arguments) return N.Result is
            pragma Unreferenced (Args);
         begin
            return (True, No_Value, 0, 0, (if Wrong then N.Zero else N.One));
         end One;
         Stats : R.Report;
      begin
         --  Given shared fixtures, reading gives Go's row counts.
         Assert (Natural (Data.Rows.Length) = Expected, Path);
         Assert (Fixtures.Column (Data, "group") = 15, "last column");
         Assert (Fixtures.Column (Data, "missing") = 0, "missing column");
         --  Given exact values, replay passes O, X and P in both types.
         Stats := R.Run (Data, "exit_normal", One'Access);
         Assert (Stats.Rows > 0 and Stats.Error_Rows = 0, "row counts");
         Assert (Stats.X_Rows > 0 and Stats.Worst = 0.0, "routes");
         Assert (R.Within (1.0, 1.0, 0.0), "equality");
         Assert (R.Within (1.0, 0.0, 1.0), "inclusive bound");
         Assert (not R.Within (1.0, 0.0, 0.0), "zero scale");
         Assert
           (not R.Within (Fixtures.Number ("nan").Value, 0.0, 1.0),
            "NaN fails");
         Wrong := True;
         Stats := R.Run (Data, "exit_normal", One'Access);
         Assert (False, "wrong result accepted");
      exception
         when E : R.Replay_Error =>
            Assert
              (Ada.Strings.Fixed.Index
                 (Ada.Exceptions.Exception_Message (E), "route O")
               > 0,
               "wrong replay failure");
      end Check_Replay;

      procedure Replay_Values (T : in out Test) is
         pragma Unreferenced (T);
         procedure Check_F is new Check_Replay (Float_32);
         procedure Check_D is new Check_Replay (Float_64);
      begin
         Check_F ("tests/fixtures/values_f32.tsv", 2857);
         Check_D ("tests/fixtures/values.tsv", 2905);
      end Replay_Values;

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
      end Check_Constants;

      procedure Public_Data (T : in out Test) is
         pragma Unreferenced (T);
         package F renames Ricemath_Fluid_Fittings.Float_32;
         package D renames Ricemath_Fluid_Fittings.Float_64;
         procedure Check_F is new Check_Constants (F);
         procedure Check_D is new Check_Constants (D);
         Single : constant F.Result := (True, No_Value, 0, 0, 0.5);
         Double : constant D.Result := (True, No_Value, 0, 0, 0.5);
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
      Result.Add_Test
        (Caller.Create ("fixture errors", Checks.Reader_Errors'Access));
      Result.Add_Test
        (Caller.Create ("replay values", Checks.Replay_Values'Access));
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
