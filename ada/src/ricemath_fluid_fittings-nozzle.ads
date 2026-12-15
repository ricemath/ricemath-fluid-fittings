generic
   type Real is digits <>;
package Ricemath_Fluid_Fittings.Nozzle with SPARK_Mode => Off is
   --  Nozzle formulas use IEEE arithmetic and elementary functions.
   package N is new Numerics (Real);
   --  All results are dimensionless. Diameters use one length unit.
   --  b=d_o/d. Invalid_Input: finite positive d_o, then d, then d_o < d.
   --  Further checks follow these checks. No_Value: nonfinite result.
   --  C=0.9900-0.2262*b^4.1-(0.00175*b^2-0.0033*b^4.15)*(1e6/re_d)^1.15.
   --  re_d is the pipe Reynolds number; finite positive re_d is checked last.
   function Isa_1932_Nozzle_Coefficient (D, D_O, Re_D : Real) return N.Result;
   --  C=0.9965-0.00653*sqrt(b*1e6/re_d).
   --  re_d is the pipe Reynolds number; finite positive re_d is checked last.
   function Long_Radius_Nozzle_Coefficient
     (D, D_O, Re_D : Real) return N.Result;
   --  C=0.9858-0.196*b^4.5. Errors: diameter rules above.
   function Venturi_Nozzle_Coefficient (D, D_O : Real) return N.Result;
   --  u=(p1-p2)/p1, t=ln_1p(-u), g=exp(2*t/kappa),
   --  w=-exp_m1(t*(kappa-1)/kappa), om4=(1-b)*(1+b+b^2+b^3).
   --  eps=sqrt(kappa*g/(kappa-1)*om4/(1-b^4*g)*(w/u)).
   --  Pressures use Pa; kappa is dimensionless. Equal pressures give one.
   --  Errors: diameter rules, finite positive p1, p2, p2 <= p1,
   --  then finite kappa > 1. Correlation validity ranges are not checked.
   function Nozzle_Expansibility
     (D, D_O, P1, P2, Kappa : Real) return N.Result;
end Ricemath_Fluid_Fittings.Nozzle;
