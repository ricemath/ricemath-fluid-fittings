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
   package Foundation_Tests is
      type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
      procedure Version_Matches (T : in out Test);
      procedure Error_Text (T : in out Test);
      procedure Public_Data (T : in out Test);
   end Foundation_Tests;

   package body Foundation_Tests is
      use AUnit.Assertions;
      use Ricemath_Fluid_Fittings;
   
      procedure Version_Matches (T : in out Test) is
         pragma Unreferenced (T);
         File  : Ada.Text_IO.File_Type;
         Found : Boolean := False;
      begin
         --  Given Cargo.toml, when Version is read, then the versions agree.
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               Line : constant String := Ada.Text_IO.Get_Line (File);
            begin
               if Line = "version = """ & Version & """" then
                  Found := True;
                  exit;
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         Assert (Found, "Version differs from Cargo.toml");
      end Version_Matches;
   
      procedure Error_Text (T : in out Test) is
         pragma Unreferenced (T);
         Invalid   : constant Error := (Invalid_Input, 1, 1, "r", "d");
         Overflow  : constant Error := (No_Value, 0, 1, "r");
         Iteration : constant Error := (No_Convergence, 0, 1, "r");
         Empty     : constant Error := (Invalid_Input, 0, 0, "", "");
      begin
         --  Given each Rust variant, when displayed, then its text is exact.
         Assert (Display (Invalid) = "invalid input d: r", "invalid input");
         Assert (Display (Overflow) = "no value: r", "no value");
         Assert (Display (Iteration) = "no convergence: r", "no convergence");
         Assert (Display (Empty) = "invalid input : ", "empty strings");
      end Error_Text;
   
      generic
         type Real is digits <>;
      procedure Check (Actual, Expected : Real; Message : String);
   
      procedure Check (Actual, Expected : Real; Message : String) is
      begin
         Assert (Actual = Expected, Message);
      end Check;
   
      procedure Check_Count (Actual, Expected : Natural);
   
      procedure Check_Count (Actual, Expected : Natural) is
      begin
         Assert (Actual = Expected, "mantissa");
      end Check_Count;
   
      procedure Public_Data (T : in out Test) is
         pragma Unreferenced (T);
         package F renames Ricemath_Fluid_Fittings.Float_32;
         package D renames Ricemath_Fluid_Fittings.Float_64;
         procedure Check_F is new Check (Float);
         procedure Check_D is new Check (Long_Float);
         Single : constant F.Result :=
           (Success => True, Value => 0.5, others => <>);
         Double : constant D.Result :=
           (Success => True, Value => 0.5, others => <>);
         Failed : constant D.Result :=
           (False, No_Value, 0, 1, (No_Value, 0, 1, "r"));
      begin
         --  Both instances must retain the public Rust constants.
         Check_F (F.Zero, 0.0, "Float zero");
         Check_D (D.Zero, 0.0, "Double zero");
         Check_F (F.One, 1.0, "Float one");
         Check_D (D.One, 1.0, "Double one");
         Check_F (F.Two, 2.0, "Float two");
         Check_D (D.Two, 2.0, "Double two");
         Check_F (F.Half, 0.5, "Float half");
         Check_D (D.Half, 0.5, "Double half");
         Check_F (F.Pi, Float (Long_Float'(3.141592653589793)), "Float pi");
         Check_D (D.Pi, 3.141592653589793, "Double pi");
         Check_F (F.Epsilon, 2.0**(-23), "Float epsilon");
         Check_D (D.Epsilon, 2.0**(-52), "Double epsilon");
         Check_F (F.Max, Float'Last, "Float max");
         Check_D (D.Max, Long_Float'Last, "Double max");
         Check_Count (F.Mantissa_Digits, 24);
         Check_Count (D.Mantissa_Digits, 53);
         Check_D (Long_Float (Single.Value), Double.Value, "result value");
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
   end Foundation_Tests;

   package Caller is new AUnit.Test_Caller (Foundation_Tests.Test);

   function Suite return AUnit.Test_Suites.Access_Test_Suite;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test
        (Caller.Create ("version", Foundation_Tests.Version_Matches'Access));
      Result.Add_Test
        (Caller.Create ("error text", Foundation_Tests.Error_Text'Access));
      Result.Add_Test
        (Caller.Create ("public data", Foundation_Tests.Public_Data'Access));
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
