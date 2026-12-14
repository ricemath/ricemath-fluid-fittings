generic
   type Real is digits <>;
package Ricemath_Fluid_Fittings.Numerics with SPARK_Mode => Off is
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

   --  A failed result contains an error value and has no numeric value.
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
end Ricemath_Fluid_Fittings.Numerics;
