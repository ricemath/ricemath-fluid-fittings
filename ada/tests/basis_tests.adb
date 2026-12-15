with Ada.Strings.Unbounded;
with Ada.Unchecked_Conversion;
with Interfaces;
with AUnit.Assertions;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with Fixture_Support;
with Ricemath_Fluid_Fittings.Basis;
with Ricemath_Fluid_Fittings.Basis_Float_32;
with Ricemath_Fluid_Fittings.Basis_Float_64;

package body Basis_Tests
  with SPARK_Mode => Off
is
   --  Tests use IEEE special values and host floating-point arithmetic.
   use AUnit.Assertions;
   use Ada.Strings.Unbounded;
   use Ricemath_Fluid_Fittings;
   use Fixture_Support;

   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Replay_32 (T : in out Test);
   procedure Replay_64 (T : in out Test);
   procedure Properties (T : in out Test);

   generic
      with package B is new Basis (<>);
   package Cases is
      procedure Replay_All (Path : String);
      procedure Check_Properties;
   end Cases;

   package body Cases is
      use B;
      use N;
      function Bits_32 is new
        Ada.Unchecked_Conversion (Interfaces.Unsigned_32, Float);
      function Bits_64 is new
        Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);
      function Input (A : Numeric) return Real;
      function Input (A : Numeric) return Real is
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
               raise Fixture_Error with "missing basis argument";
         end case;
         if Real'Machine_Mantissa = 24 then
            return Real (Bits_32 (U32));
         end if;
         return Real (Bits_64 (U64));
      end Input;

      procedure Evaluate
        (R : Row; Value : out Real; Error_Text : out Unbounded_String);
      procedure Evaluate
        (R : Row; Value : out Real; Error_Text : out Unbounded_String)
      is
         A : constant Real := Input (R.Args (1));
         C : constant Real := Input (R.Args (2));
         D : constant Real := Input (R.Args (3));
         Y : constant Result :=
           (if R.Function_Name = "change_k_basis"
            then Change_K_Basis (A, C, D)
            elsif R.Function_Name = "pressure_drop"
            then Pressure_Drop (A, C, D)
            else K_From_Pressure_Drop (A, C, D));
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

      --  Given all basis rows, replay checks O, X, P and error names.
      procedure Replay_All (Path : String) is
         Report : Replay_Report;
      begin
         Replay_One (Path, "change_k_basis", Report);
         Assert (Report = (62, 14, 48), "basis replay counts");
         Replay_One (Path, "pressure_drop", Report);
         Assert (Report = (36, 12, 24), "pressure replay counts");
         Replay_One (Path, "k_from_pressure_drop", Report);
         Assert (Report = (32, 14, 0), "inverse replay counts");
      end Replay_All;

      function Value (Y : Result) return Real;
      function Value (Y : Result) return Real is
      begin
         Assert (Y.Success, "expected a value");
         return Y.Value;
      end Value;
      procedure Close (A, C, K : Real);
      procedure Close (A, C, K : Real) is
      begin
         Assert (abs (A - C) <= K * Epsilon * abs C, "property bound");
      end Close;
      --  Given fixed flow, changing the basis preserves loss and round trips.
      procedure Check_Properties is
         type Triples is
           array (Positive range <>, Positive range <>) of Long_Float;
         Basis_Data                     : constant Triples (1 .. 3, 1 .. 3) :=
           ((0.5, 0.1, 0.05), (2.0, 0.025, 0.3), (12.0, 1.0, 1.25));
         Inverse_Data                   : constant Triples (1 .. 3, 1 .. 3) :=
           ((0.3, 1.2, 15.0), (4.0, 998.2, -0.4), (1.0e-3, 850.0, 3.0));
         K1, D1, D2, K2, V2, Rho, V, Dp : Real;
      begin
         for I in Basis_Data'Range (1) loop
            K1 := From_F64 (Basis_Data (I, 1));
            D1 := From_F64 (Basis_Data (I, 2));
            D2 := From_F64 (Basis_Data (I, 3));
            V2 := From_F64 (2.5) * (D1 / D2) * (D1 / D2);
            K2 := Value (Change_K_Basis (K1, D1, D2));
            Close
              (Value (Pressure_Drop (K2, 998.0, V2)),
               Value (Pressure_Drop (K1, 998.0, 2.5)),
               16.0);
            Close (Value (Change_K_Basis (K2, D2, D1)), K1, 16.0);
         end loop;
         for I in Inverse_Data'Range (1) loop
            K1 := From_F64 (Inverse_Data (I, 1));
            Rho := From_F64 (Inverse_Data (I, 2));
            V := From_F64 (Inverse_Data (I, 3));
            Dp := Value (Pressure_Drop (K1, Rho, V));
            Close (Value (K_From_Pressure_Drop (Dp, Rho, V)), K1, 8.0);
         end loop;
      end Check_Properties;
   end Cases;
   package Single is new Cases (Basis_Float_32);
   package Double is new Cases (Basis_Float_64);
   procedure Replay_32 (T : in out Test) is
      pragma Unreferenced (T);
   begin
      Single.Replay_All ("tests/fixtures/values_f32.tsv");
   end Replay_32;
   procedure Replay_64 (T : in out Test) is
      pragma Unreferenced (T);
   begin
      Double.Replay_All ("tests/fixtures/values.tsv");
   end Replay_64;
   procedure Properties (T : in out Test) is
      pragma Unreferenced (T);
   begin
      Single.Check_Properties;
      Double.Check_Properties;
   end Properties;
   package Caller is new AUnit.Test_Caller (Test);
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      S.Add_Test (Caller.Create ("basis replay f32", Replay_32'Access));
      S.Add_Test (Caller.Create ("basis replay f64", Replay_64'Access));
      S.Add_Test (Caller.Create ("basis properties", Properties'Access));
      return S;
   end Suite;
end Basis_Tests;
