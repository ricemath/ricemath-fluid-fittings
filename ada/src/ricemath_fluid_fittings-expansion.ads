generic
   type Real is digits <>;
package Ricemath_Fluid_Fittings.Expansion with SPARK_Mode => Off is
   --  Expansion uses IEEE floating-point arithmetic.
   package N is new Numerics (Real);
   --  K=(1-(d1/d2)^2)^2, referred to upstream velocity, dimensionless.
   --  Diameters use one length unit. Equal diameters give zero.
   --  Invalid_Input: finite positive d1, then d2, then d1 <= d2.
   --  No_Value: nonfinite result. The difference form keeps accuracy near one.
   function Expansion_Sudden (D1, D2 : Real) return N.Result;
end Ricemath_Fluid_Fittings.Expansion;
