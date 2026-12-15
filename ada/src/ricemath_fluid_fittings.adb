with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Fluid_Fittings
  with SPARK_Mode => On
is
   function Display (Fault : Error) return String
   is (case Fault.Kind is
         when Invalid_Input  =>
           "invalid input " & Fault.Name & ": " & Fault.Reason,
         when No_Value       => "no value: " & Fault.Reason,
         when No_Convergence => "no convergence: " & Fault.Reason);

   function Display (Fault : Batch_Error) return String is
      --  Natural'Image has one leading space. Rust prints no leading space.
      Found    : constant String := Natural'Image (Fault.Found);
      Expected : constant String := Natural'Image (Fault.Expected);
   begin
      return
        "slice length "
        & Found (2 .. Found'Last)
        & " differs from "
        & Expected (2 .. Expected'Last);
   end Display;
   package body Numerics
     with SPARK_Mode => Off
   is
      --  Elementary functions use the target floating-point arithmetic.
      package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
      function Sqrt (Value : Real) return Real renames Math.Sqrt;
      function Exp (Value : Real) return Real renames Math.Exp;
      function Ln (Value : Real) return Real renames Math.Log;
      function Powf (Value, Power : Real) return Real
      is (Math."**" (Value, Power));
      function Sin (Value : Real) return Real renames Math.Sin;
      function Cos (Value : Real) return Real renames Math.Cos;
      function Tan (Value : Real) return Real renames Math.Tan;

      function Exp_M1 (Value : Real) return Real is
         Term : Real := Value;
         Sum  : Real := Value;
         Next : Real;
      begin
         if abs Value > Half then
            return Exp (Value) - One;
         end if;
         --  Taylor terms avoid subtracting nearly equal numbers at zero.
         for Index in 2 .. 64 loop
            Term := (Term * Value) / Real (Index);
            Next := Sum + Term;
            exit when Next = Sum;
            Sum := Next;
         end loop;
         return Sum;
      end Exp_M1;

      function Ln_1p (Value : Real) return Real is
         U : constant Real := One + Value;
      begin
         if U = One then
            return Value;
         elsif abs Value <= Half then
            --  Correct the rounding of 1+x before division cancels x.
            return Ln (U) * (Value / (U - One));
         else
            return Ln (U);
         end if;
      end Ln_1p;
   end Numerics;
end Ricemath_Fluid_Fittings;
