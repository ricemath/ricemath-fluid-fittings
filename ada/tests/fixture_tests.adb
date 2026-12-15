with Ada.Exceptions;
with Ada.Text_IO;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with AUnit.Assertions;
with Fixture_Support;
with Ricemath_Fluid_Fittings;

package body Fixture_Tests
  with SPARK_Mode => Off
is
   --  Fixture tests use host floating-point arithmetic and file I/O.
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
      Assert (Number ("+inf", 1).Kind = Positive_Infinity, "signed inf");
      Assert (Number ("1.25", 1).Value = 1.25, "decimal");
   end Reader;

   procedure Check_File_Errors;
   procedure Check_File_Errors is
      use Ada.Text_IO;
      Source, File : File_Type;
      Header, Data : Unbounded_String;
      Seen         : Natural := 0;
      procedure Visit (R : Row);
      procedure Visit (R : Row) is
      begin
         Seen := Seen + 1;
         Assert (R.Line = 3, "physical line includes comments and header");
      end Visit;
   begin
      Open (Source, In_File, "tests/fixtures/values.tsv");
      loop
         declare
            Text : constant String := Get_Line (Source);
         begin
            if Text (Text'First) /= '#' then
               Header := To_Unbounded_String (Text);
               Data := To_Unbounded_String (Get_Line (Source));
               exit;
            end if;
         end;
      end loop;
      Close (Source);
      Create (File, Out_File, "target/ada/reader-case.tsv");
      Put_Line (File, "# comment" & ASCII.CR);
      Put_Line (File, To_String (Header) & ASCII.CR);
      Put_Line (File, To_String (Data) & ASCII.CR);
      Close (File);
      Read ("target/ada/reader-case.tsv", Visit'Access);
      Assert (Seen = 1, "CRLF and comments");
      Create (File, Out_File, "target/ada/reader-case.tsv");
      Put_Line (File, To_String (Header));
      Put_Line (File, "bad row");
      Close (File);
      begin
         Read ("target/ada/reader-case.tsv", Visit'Access);
         Assert (False, "bad file accepted");
      exception
         when E : Fixture_Error =>
            Assert
              (Ada.Strings.Fixed.Index
                 (Ada.Exceptions.Exception_Message (E), "line 2:")
               = 1,
               "file error line");
      end;
      Create (File, Out_File, "target/ada/reader-case.tsv");
      Close (File);
      begin
         Read ("target/ada/reader-case.tsv", Visit'Access);
         Assert (False, "empty file accepted");
      exception
         when Fixture_Error =>
            null;
      end;
   end Check_File_Errors;

   procedure Check_Row_Syntax;
   procedure Check_Row_Syntax is
      File         : Ada.Text_IO.File_Type;
      Data         : Unbounded_String;
      R            : Row;
      Tab_Position : Natural;
   begin
      Ada.Text_IO.Open
        (File, Ada.Text_IO.In_File, "tests/fixtures/values.tsv");
      loop
         declare
            Text : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Text (Text'First) /= '#' then
               Data := To_Unbounded_String (Ada.Text_IO.Get_Line (File));
               exit;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Tab_Position :=
        Ada.Strings.Fixed.Index
          (To_String (Data), String'(1 => ASCII.HT), Ada.Strings.Backward);
      Delete (Data, Tab_Position + 1, Length (Data));
      R := Parse (To_String (Data), 42);
      Assert (Length (R.Group) = 0, "trailing empty field was lost");
      Tab_Position :=
        Ada.Strings.Fixed.Index (To_String (Data), String'(1 => ASCII.HT));
      Replace_Element (Data, Tab_Position + 1, '?');
      begin
         R := Parse (To_String (Data), 42);
         Assert (False, "bad numeric field accepted");
      exception
         when E : Fixture_Error =>
            Assert
              (Ada.Strings.Fixed.Index
                 (Ada.Exceptions.Exception_Message (E), "line 42:")
               = 1,
               "numeric error line");
      end;
   end Check_Row_Syntax;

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
      Check_File_Errors;
      Check_Row_Syntax;
      Reject ("bad");
      declare
         Invalid : Numeric;
      begin
         Invalid := Number ("", 42);
         Assert (False, "empty number accepted " & Invalid.Kind'Image);
      exception
         when Fixture_Error =>
            null;
      end;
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
      Assert (From_F64 (0.5) = Half and To_F64 (Half) = 0.5, "conversion");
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

   generic
      with package N is new Ricemath_Fluid_Fittings.Numerics (<>);
   procedure Check_Dispatch;

   procedure Check_Dispatch is
      Report  : Replay_Report;
      Corrupt : Boolean := False;
      procedure Exit_Value
        (R : Row; Value : out N.Real; Error_Text : out Unbounded_String);
      procedure Exit_Value
        (R : Row; Value : out N.Real; Error_Text : out Unbounded_String)
      is
         pragma Unreferenced (R);
      begin
         Value := N.One;
         Error_Text := To_Unbounded_String ("-");
      end Exit_Value;
      procedure Echo
        (R : Row; Value : out N.Real; Error_Text : out Unbounded_String);
      procedure Echo
        (R : Row; Value : out N.Real; Error_Text : out Unbounded_String) is
      begin
         Value := N.From_F64 (R.Oracle);
         Error_Text := R.Error_Text;
         if Corrupt and R.Error_Text /= "-" then
            Error_Text := To_Unbounded_String ("InvalidInput:wrong");
         end if;
      end Echo;
      procedure Mock is new Replay (N, Echo);
      procedure Run is new Replay (N, Exit_Value);
   begin
      Run
        ((if N.Mantissa_Digits = 24
          then "tests/fixtures/values_f32.tsv"
          else "tests/fixtures/values.tsv"),
         "exit_normal",
         Report);
      Assert (Report.Rows > 0 and Report.Error_Rows = 0, "replay dispatch");
      Mock ("tests/fixtures/values.tsv", "cv_to_kv", Report);
      Assert (Report.Error_Rows > 0 and Report.X_Rows > 0, "error and X rows");
      Corrupt := True;
      begin
         Mock ("tests/fixtures/values.tsv", "cv_to_kv", Report);
         Assert (False, "wrong error argument accepted");
      exception
         when Fixture_Error =>
            null;
      end;
      begin
         Run ("tests/fixtures/values.tsv", "absent", Report);
         Assert (False, "missing function accepted");
      exception
         when Fixture_Error =>
            null;
      end;
   end Check_Dispatch;

   --  Given replay bounds, correct values pass and perturbed values fail.
   procedure Replay_Guards (T : in out Test) is
      pragma Unreferenced (T);
      State : Replay_State;
      R     : Row;
      procedure Single is new
        Check_Dispatch (Ricemath_Fluid_Fittings.Float_32);
      procedure Double is new
        Check_Dispatch (Ricemath_Fluid_Fittings.Float_64);
      procedure Reject (Value : Long_Float; Route : String);
      procedure Reject (Value : Long_Float; Route : String) is
      begin
         Check (R, Value, 2.0**(-52), State);
         Assert (False, "accepted broken " & Route);
      exception
         when E : Fixture_Error =>
            Assert
              (Ada.Strings.Fixed.Index
                 (Ada.Exceptions.Exception_Message (E), Route)
               > 0,
               "wrong failing route");
      end Reject;
      procedure Visit (Item : Row);
      procedure Visit (Item : Row) is
      begin
         if Item.Error_Text = "-" then
            Check (Item, Item.Oracle, 2.0**(-52), State);
         end if;
      end Visit;
   begin
      Single;
      Double;
      Read ("tests/fixtures/values.tsv", Visit'Access);
      Reset (State);
      R.Line := 42;
      R.Mono := To_Unbounded_String ("-");
      R.Oracle := 1.0;
      R.Scale := 1.0;
      R.K := 16.0;
      Reject (2.0, "route O");
      R.X := (Kind => Not_A_Number);
      Reject (1.0, "route X");
      R.X := (Kind => Absent);
      R.K := 0.0;
      R.Mono := To_Unbounded_String ("up");
      R.Group := To_Unbounded_String ("test");
      Check (R, 1.0, 2.0**(-52), State);
      R.Oracle := 0.0;
      R.Scale := 0.0;
      Reject (0.0, "route P");
      Reset (State);
      Reject (Long_Float'Succ (0.0), "route O");
   end Replay_Guards;
end Fixture_Tests;
