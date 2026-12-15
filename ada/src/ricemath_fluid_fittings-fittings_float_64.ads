with Ricemath_Fluid_Fittings.Bend;
with Ricemath_Fluid_Fittings.Contraction;

package Ricemath_Fluid_Fittings.Fittings_Float_64
  with SPARK_Mode => Off
is
   --  Instances use IEEE floating-point arithmetic.
   package Bends is new Bend (Long_Float);
   package Contractions is new Contraction (Long_Float);
end Ricemath_Fluid_Fittings.Fittings_Float_64;
