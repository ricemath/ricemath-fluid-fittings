with Ricemath_Fluid_Fittings.Bend;
with Ricemath_Fluid_Fittings.Contraction;

package Ricemath_Fluid_Fittings.Fittings_Float_32
  with SPARK_Mode => Off
is
   --  Instances use IEEE floating-point arithmetic.
   package Bends is new Bend (Float);
   package Contractions is new Contraction (Float);
end Ricemath_Fluid_Fittings.Fittings_Float_32;
