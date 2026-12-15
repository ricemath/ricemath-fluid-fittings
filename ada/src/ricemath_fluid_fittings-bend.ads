generic
   type Real is digits <>;
package Ricemath_Fluid_Fittings.Bend with SPARK_Mode => Off is
   --  Bend formulas require IEEE arithmetic and elementary functions.
   package N is new Numerics (Real);

   --  r=rc/d, a=angle*pi/180, s=sin(a/2); dimensionless pipe-velocity K:
   --  K=fd*a*r+(0.10+2.4*fd)*s+6.6*fd*(sqrt(s)+s)/r^(angle/45).
   --  Lengths share a unit; angle is degrees; fd is Darcy friction.
   --  Invalid_Input: positive d, rc; angle in (0,180]; fd >= 0, all finite.
   --  No_Value: nonfinite K. Checks follow this order.
   function Bend_Rounded (D, Rc, Angle, Fd : Real) return N.Result;

   --  s=sin(angle*pi/360); K=0.42*s+2.56*(s*s*s), dimensionless,
   --  using pipe velocity. Angle is degrees. Invalid_Input requires
   --  finite angle in (0,180]. No_Value means the result is nonfinite.
   function Bend_Miter (Angle : Real) return N.Result;
end Ricemath_Fluid_Fittings.Bend;
