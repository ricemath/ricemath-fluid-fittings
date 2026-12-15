with Ada.Command_Line;
with Fixture_Tests;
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
   end Checks;

   package Caller is new AUnit.Test_Caller (Checks.Test);

   package Fixture_Caller is new AUnit.Test_Caller (Fixture_Tests.Test);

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
        (Fixture_Caller.Create
           ("fixture reader", Fixture_Tests.Reader'Access));
      Result.Add_Test
        (Fixture_Caller.Create ("bad rows", Fixture_Tests.Bad_Rows'Access));
      Result.Add_Test
        (Fixture_Caller.Create ("float helpers", Fixture_Tests.Math'Access));
      Result.Add_Test
        (Fixture_Caller.Create
           ("replay guards", Fixture_Tests.Replay_Guards'Access));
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
