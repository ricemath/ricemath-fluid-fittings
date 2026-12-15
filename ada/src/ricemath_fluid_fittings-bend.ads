generic
   type Real is digits <>;
package Ricemath_Fluid_Fittings.Bend with SPARK_Mode => Off is
   --  Bend formulas require IEEE arithmetic and elementary functions.
   package N is new Numerics (Real);

   --  r=rc/d, a=angle*pi/180, s=sin(a/2).
   --  K=fd*a*r+(0.10+2.4*fd)*s+6.6*fd*(sqrt(s)+s)/r^(angle/45).
   --  K uses pipe velocity. Lengths share a unit; angle is degrees;
   --  fd is the dimensionless Darcy factor. Invalid_Input checks finite
   --  positive d, rc, then angle in (0,180], then finite fd >= 0.
   --  No_Value means the result is nonfinite.
   function Bend_Rounded (D, Rc, Angle, Fd : Real) return N.Result;

   --  s=sin(angle*pi/360); K=0.42*s+2.56*(s*s*s), dimensionless,
   --  using pipe velocity. Angle is degrees. Invalid_Input requires
   --  finite angle in (0,180]. No_Value means the result is nonfinite.
   function Bend_Miter (Angle : Real) return N.Result;
end Ricemath_Fluid_Fittings.Bend;
