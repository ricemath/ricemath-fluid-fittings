with Ada.Numerics.Generic_Elementary_Functions;

package Ricemath_Fluid_Fittings
  with SPARK_Mode => Off
is
   --  Generic numerical operations use target floating-point arithmetic.
   Version : constant String := "0.1.1";

   type Error_Kind is (Invalid_Input, No_Value, No_Convergence);
   --  Length discriminants keep error values free of heap allocation.
   type Error
     (Kind          : Error_Kind;
      Name_Length   : Natural;
      Reason_Length : Natural)
   is record
      Reason : String (1 .. Reason_Length);
      case Kind is
         when Invalid_Input =>
            Name : String (1 .. Name_Length);

         when No_Value | No_Convergence =>
            null;
      end case;
   end record;

   function Display (Fault : Error) return String
   with
     Pre =>
       Fault.Reason_Length <= Natural'Last - 16
       and then (if Fault.Kind = Invalid_Input
                 then
                   Fault.Name_Length
                   <= Natural'Last - 16 - Fault.Reason_Length);

   type Batch_Error_Kind is (Length_Mismatch);
   type Batch_Error (Kind : Batch_Error_Kind := Length_Mismatch) is record
      case Kind is
         when Length_Mismatch =>
            Expected : Natural;
            Found    : Natural;
      end case;
   end record;

   function Display (Fault : Batch_Error) return String;

   type Taps is (Corner, Flange, D_And_Half_D);
   type Meter_Kind is
     (Orifice, Isa_1932_Nozzle, Long_Radius_Nozzle, Venturi_Nozzle);
   type Meter (Kind : Meter_Kind := Orifice) is record
      case Kind is
         when Orifice =>
            Arrangement : Taps;

         when others =>
            null;
      end case;
   end record;

   generic
      type Real is digits <>;
   package Numerics with SPARK_Mode => Off is
      --  Floating-point constants require the target IEEE arithmetic model.
      Zero            : constant Real := Real (Long_Float'(0.0));
      One             : constant Real := Real (Long_Float'(1.0));
      Two             : constant Real := Real (Long_Float'(2.0));
      Half            : constant Real := Real (Long_Float'(0.5));
      Pi_64           : constant Long_Float := 3.141592653589793;
      Pi              : constant Real := Real (Pi_64);
      Epsilon         : constant Real := Real'Model_Epsilon;
      Max             : constant Real := Real'Last;
      Mantissa_Digits : constant Positive := Real'Machine_Mantissa;

      function From_F64 (Value : Long_Float) return Real
      is (Real (Value));
      function To_F64 (Value : Real) return Long_Float
      is (Long_Float (Value));
      function Absolute (Value : Real) return Real
      is (abs Value);
      function Is_Finite (Value : Real) return Boolean
      is (Value'Valid and then Value >= -Max and then Value <= Max);
      package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
      function Sqrt (Value : Real) return Real
      is (Math.Sqrt (Value));
      function Exp (Value : Real) return Real
      is (Math.Exp (Value));
      function Ln (Value : Real) return Real
      is (Math.Log (Value));
      function Powf (Value, Power : Real) return Real
      is (Math."**" (Value, Power));
      function Sin (Value : Real) return Real
      is (Math.Sin (Value));
      function Cos (Value : Real) return Real
      is (Math.Cos (Value));
      function Tan (Value : Real) return Real
      is (Math.Tan (Value));

      --  Correct rounding in exp(x) and 1+x before subtracting near zero.
      function Exp_M1 (Value : Real) return Real
      is (declare
            U : constant Real := Exp (Value);
          begin
            (if abs Value <= Epsilon / Two or else U = One
             then Value
             elsif abs Value > Half
             then U - One
             else (U - One) * (Value / Ln (U))));
      function Ln_1p (Value : Real) return Real
      is (declare
            U : constant Real := One + Value;
          begin
            (if U = One
             then Value
             elsif abs Value <= Half
             then Ln (U) * (Value / (U - One))
             else Ln (U)));

      type Result
        (Success       : Boolean := True;
         Fault_Kind    : Error_Kind := No_Value;
         Name_Length   : Natural := 0;
         Reason_Length : Natural := 0)
      is record
         case Success is
            when True =>
               Value : Real;

            when False =>
               Fault : Error (Fault_Kind, Name_Length, Reason_Length);
         end case;
      end record;
   end Numerics;

   package Float_32 is new Numerics (Float);
   package Float_64 is new Numerics (Long_Float);
end Ricemath_Fluid_Fittings;
