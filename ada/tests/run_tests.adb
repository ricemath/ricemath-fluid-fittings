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
      procedure Fixture_Tables (T : in out Test);
      procedure Reader_Errors (T : in out Test);
      procedure Replay_Rules (T : in out Test);
      procedure Replay_Values (T : in out Test);
      procedure Replay_Edges (T : in out Test);
      procedure Replay_Errors (T : in out Test);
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

      procedure Fixture_Tables (T : in out Test) is
         pragma Unreferenced (T);
         procedure Check (Path : String; Expected : Natural);
         procedure Check (Path : String; Expected : Natural) is
            Table : constant Fixtures.Table := Fixtures.Read (Path);
         begin
            Assert (Natural (Table.Rows.Length) = Expected, Path);
            Assert (Fixtures.Column (Table, "function") = 1, "first column");
            Assert (Fixtures.Column (Table, "group") = 15, "last column");
            Assert (Fixtures.Column (Table, "missing") = 0, "missing column");
         end Check;
      begin
         --  Given shared fixtures, when read, then counts match Go's tests.
         Check ("tests/fixtures/values.tsv", 2905);
         Check ("tests/fixtures/values_f32.tsv", 2857);
      end Fixture_Tables;

      procedure Reader_Errors (T : in out Test) is
         pragma Unreferenced (T);
         use Ada.Exceptions;
         use Fixtures;
         Tab  : constant Character := ASCII.HT;
         LF   : constant Character := ASCII.LF;
         procedure Reject (Text, Line : String);
         procedure Reject (Text, Line : String) is
         begin
            declare
               Data : constant Table := Parse (Text);
            begin
               Assert (Data.Rows.Is_Empty, "malformed table accepted");
               Assert (False, "malformed table accepted");
            end;
         exception
            when E : Fixture_Error =>
               Assert
                 (Ada.Strings.Fixed.Index (Exception_Message (E), Line) > 0,
                  "error must name the line: " & Exception_Message (E));
         end Reject;
         Data : constant Table :=
           Parse
             ("# comment"
              & LF
              & "a"
              & Tab
              & "b"
              & ASCII.CR
              & LF
              & Tab
              & "-"
              & ASCII.CR
              & LF);
         function Bits is new
           Ada.Unchecked_Conversion (Long_Float, Interfaces.Unsigned_64);
         use type Interfaces.Unsigned_64;
      begin
         --  Given malformed rows, when read, then errors name their line.
         Reject ("", "line 1");
         Reject ("# only comment" & LF, "line 2");
         Reject ("a" & Tab & "b" & LF & "1" & LF, "line 2");
         Reject ("a" & LF & "1" & Tab & "2", "line 2");
         Assert
           (Data.Rows.First_Element.Values.First_Element = "",
            "empty fields must stay empty");
         Assert (not Number ("-").Present, "dash means absent");
         Assert (Number ("1e-3").Value = 0.001, "decimal exponent");
         Assert
           (Bits (Number ("-0.0").Value) = 16#8000_0000_0000_0000#,
            "signed zero");
         Assert
           (Bits (Number ("inf").Value) = 16#7ff0_0000_0000_0000#, "infinity");
         Assert
           (Bits (Number ("-inf").Value) = 16#fff0_0000_0000_0000#,
            "negative infinity");
         Assert (Bits (Number ("NaN").Value) = 16#7ff8_0000_0000_0000#, "NaN");
      end Reader_Errors;

      procedure Replay_Rules (T : in out Test) is
         pragma Unreferenced (T);
         package F is new Replay (Float_32);
         package D is new Replay (Float_64);
         Data : constant Fixtures.Table :=
           Fixtures.Read ("tests/fixtures/values.tsv");
         function Zero (Args : D.Arguments) return Float_64.Result;
         function Zero (Args : D.Arguments) return Float_64.Result is
            pragma Unreferenced (Args);
         begin
            return (True, No_Value, 0, 0, 0.0);
         end Zero;
      begin
         --  Given tolerance checks, when wrong, then replay rejects them.
         Assert (D.Within (1.0, 1.0, 0.0), "exact equality");
         Assert (F.Within (1.0, 1.0, 0.0), "single equality");
         Assert (not D.Within (1.0, 0.0, 0.0), "zero scale");
         Assert (D.Within (1.0, 0.0, 1.0), "inclusive bound");
         Assert
           (not D.Within (Fixtures.Number ("nan").Value, 0.0, 1.0),
            "NaN must fail bounds");
         declare
            Report : constant D.Report :=
              D.Run (Data, "cv_to_kv", Zero'Access);
         begin
            Assert (Report.Rows = 0, "wrong replay accepted");
         end;
      exception
         when D.Replay_Error =>
            null;
      end Replay_Rules;

      generic
         with package N is new Numerics (<>);
      procedure Check_Replay (Path : String);

      procedure Check_Replay (Path : String) is
         package R is new Replay (N);
         Data  : constant Fixtures.Table := Fixtures.Read (Path);
         function One (Args : R.Arguments) return N.Result;
         function One (Args : R.Arguments) return N.Result is
            pragma Unreferenced (Args);
         begin
            return (True, No_Value, 0, 0, N.One);
         end One;
         Stats : constant R.Report := R.Run (Data, "exit_normal", One'Access);
      begin
         --  Given exact fixture values, when replayed, then O/X/P pass.
         Assert
           (Stats.Rows > 0 and Stats.Error_Rows = 0,
            "successful replay must count rows");
         Assert (Stats.X_Rows > 0, "route X must run");
         Assert (Stats.Worst = 0.0, "exact value has no error");
      end Check_Replay;

      procedure Replay_Values (T : in out Test) is
         pragma Unreferenced (T);
         procedure Check_F is new Check_Replay (Float_32);
         procedure Check_D is new Check_Replay (Float_64);
      begin
         Check_F ("tests/fixtures/values_f32.tsv");
         Check_D ("tests/fixtures/values.tsv");
      end Replay_Values;

      procedure Replay_Edges (T : in out Test) is
         pragma Unreferenced (T);
         package R is new Replay (Float_64);
         Data  : Fixtures.Table := Fixtures.Read ("tests/fixtures/values.tsv");
         Item  : Fixtures.Row := Data.Rows.First_Element;
         Calls : Natural := 0;
         function Oracle (Args : R.Arguments) return Float_64.Result;
         function Oracle (Args : R.Arguments) return Float_64.Result is
            pragma Unreferenced (Args);
         begin
            Calls := Calls + 1;
            return
              (True,
               No_Value,
               0,
               0,
               Fixtures.Number (Data.Rows (Calls).Values (10)).Value);
         end Oracle;
         procedure Reject (Reason : String);
         procedure Reject (Reason : String) is
         begin
            Calls := 0;
            declare
               Stats : constant R.Report :=
                 R.Run (Data, "cv_to_kv", Oracle'Access);
            begin
               Assert (Stats.Rows = 0, "bad replay accepted");
            end;
         exception
            when E : R.Replay_Error =>
               Assert
                 (Ada.Strings.Fixed.Index
                    (Ada.Exceptions.Exception_Message (E), Reason)
                  > 0,
                  "wrong replay failure: "
                  & Ada.Exceptions.Exception_Message (E));
         end Reject;
         O     : constant Long_Float :=
           Fixtures.Number (Item.Values (10)).Value;
      begin
         --  Given bad X or P data, when replayed, then each route rejects it.
         Data.Rows.Clear;
         Item.Values.Replace_Element (13, "nan");
         Data.Rows.Append (Item);
         Reject ("route X");
         Data.Rows.Clear;
         Item.Values.Replace_Element (13, "-");
         Data.Rows.Append (Item);
         Item.Values.Replace_Element (10, Long_Float'Image (O / 2.0));
         Item.Values.Replace_Element (11, Long_Float'Image (O / 2.0));
         Data.Rows.Append (Item);
         Reject ("route P");
         Data.Columns.Replace_Element (2, "wrong");
         Reject ("column line");
      end Replay_Edges;

      procedure Replay_Errors (T : in out Test) is
         pragma Unreferenced (T);
         package R is new Replay (Float_64);
         Source : constant Fixtures.Table :=
           Fixtures.Read ("tests/fixtures/values.tsv");
         Data   : Fixtures.Table;
         function Fault (Args : R.Arguments) return Float_64.Result;
         function Fault (Args : R.Arguments) return Float_64.Result is
            pragma Unreferenced (Args);
            Want : constant String := Data.Rows.First_Element.Values (9);
            Name : constant String := Want (14 .. Want'Last);
         begin
            return
              (False,
               Invalid_Input,
               Name'Length,
               1,
               (Invalid_Input, Name'Length, 1, "r", Name));
         end Fault;
         function Wrong (Args : R.Arguments) return Float_64.Result;
         function Wrong (Args : R.Arguments) return Float_64.Result is
            pragma Unreferenced (Args);
         begin
            return (False, No_Value, 0, 0, (No_Value, 0, 0, ""));
         end Wrong;
      begin
         --  Given an error row, when replayed, then its kind and name match.
         Data.Columns := Source.Columns;
         for Item of Source.Rows loop
            if Item.Values (1) = "cv_to_kv"
              and then Ada.Strings.Fixed.Index
                         (Item.Values (9), "InvalidInput:")
                       = 1
            then
               Data.Rows.Append (Item);
               exit;
            end if;
         end loop;
         declare
            Stats : constant R.Report :=
              R.Run (Data, "cv_to_kv", Fault'Access);
         begin
            Assert (Stats.Rows = 1 and Stats.Error_Rows = 1, "error count");
         end;
         declare
            Stats : constant R.Report :=
              R.Run (Data, "cv_to_kv", Wrong'Access);
         begin
            Assert (Stats.Rows = 0, "wrong error accepted");
         end;
      exception
         when E : R.Replay_Error =>
            Assert
              (Ada.Strings.Fixed.Index
                 (Ada.Exceptions.Exception_Message (E), "error mismatch")
               > 0,
               "wrong error diagnostic: "
               & Ada.Exceptions.Exception_Message (E));
      end Replay_Errors;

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
        (Caller.Create ("fixture row counts", Checks.Fixture_Tables'Access));
      Result.Add_Test
        (Caller.Create ("fixture errors", Checks.Reader_Errors'Access));
      Result.Add_Test
        (Caller.Create ("replay rules", Checks.Replay_Rules'Access));
      Result.Add_Test
        (Caller.Create ("replay values", Checks.Replay_Values'Access));
      Result.Add_Test
        (Caller.Create ("replay edge cases", Checks.Replay_Edges'Access));
      Result.Add_Test
        (Caller.Create ("replay errors", Checks.Replay_Errors'Access));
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
