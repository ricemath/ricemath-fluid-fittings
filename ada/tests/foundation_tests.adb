with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Fluid_Fittings;
with Ricemath_Fluid_Fittings.Float_32;
with Ricemath_Fluid_Fittings.Float_64;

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

   procedure Public_Data (T : in out Test) is
      pragma Unreferenced (T);
      package F renames Ricemath_Fluid_Fittings.Float_32;
      package D renames Ricemath_Fluid_Fittings.Float_64;
      Single : constant F.Result :=
        (Success => True, Value => 0.5, others => <>);
      Double : constant D.Result :=
        (Success => True, Value => 0.5, others => <>);
      Failed : constant D.Result :=
        (False, No_Value, 0, 1, (No_Value, 0, 1, "r"));
   begin
      --  Given both instances, when constants are read, then Rust values agree.
      Assert (F.Zero = 0.0 and F.One = 1.0 and F.Two = 2.0, "Float units");
      Assert (D.Zero = 0.0 and D.One = 1.0 and D.Two = 2.0, "Double units");
      Assert (F.Half = 0.5 and D.Half = 0.5, "half");
      Assert (F.Pi = Float (Long_Float'(3.141592653589793)), "Float pi");
      Assert (D.Pi = 3.141592653589793, "Double pi");
      Assert (F.Epsilon = 2.0**(-23), "Float epsilon");
      Assert (D.Epsilon = 2.0**(-52), "Double epsilon");
      Assert (F.Max = Float'Last and D.Max = Long_Float'Last, "max");
      Assert (F.Mantissa_Digits = 24 and D.Mantissa_Digits = 53, "mantissa");
      Assert (Long_Float (Single.Value) = Double.Value, "result value");
      Assert (Display (Failed.Fault) = "no value: r", "result fault");
      for Tap in Taps loop
         Assert (Meter'(Orifice, Tap).Arrangement = Tap, "orifice taps");
      end loop;
      Assert (Meter_Kind'Pos (Venturi_Nozzle) = 3, "meter kinds");
   end Public_Data;
end Foundation_Tests;
