generic
   type Real is digits <>;
package Ricemath_Fluid_Fittings.Bend with SPARK_Mode => Off is
   --  Bend formulas require IEEE arithmetic and elementary functions.
   package N is new Numerics (Real);
   --  r=rc/d, a=angle*pi/180, s=sin(a/2):
   --  K=fd*a*r+(0.10+2.4*fd)*s+6.6*fd*(sqrt(s)+s)/r^(angle/45).
   --  K is dimensionless: pipe velocity; common lengths; degrees; Darcy fd.
   --  Invalid_Input: finite positive d, rc; angle in (0,180]; fd >= 0.
   --  Checks use that order. No_Value: nonfinite K.
   function Bend_Rounded (D, Rc, Angle, Fd : Real) return N.Result;
   --  K=0.42*s+2.56*(s*s*s), s=sin(angle*pi/360), pipe-velocity K.
   --  Invalid_Input: finite angle in (0,180] degrees. No_Value: nonfinite K.
   function Bend_Miter (Angle : Real) return N.Result;
end Ricemath_Fluid_Fittings.Bend;
