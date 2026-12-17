with Ricemath_Fluid_Fittings.Expansion;
with Ricemath_Fluid_Fittings.Nozzle;
with Ricemath_Fluid_Fittings.Bend;
with Ricemath_Fluid_Fittings.Contraction;

package Ricemath_Fluid_Fittings.Fittings_Float_64
  with SPARK_Mode => Off
is
   --  Instances use IEEE floating-point arithmetic.
   package Expansions is new Expansion (Long_Float);
   package Nozzles is new Nozzle (Long_Float);
   package Bends is new Bend (Long_Float);
   package Contractions is new Contraction (Long_Float);
end Ricemath_Fluid_Fittings.Fittings_Float_64;
