generic
   type Real is digits <>;
package Ricemath_Fluid_Fittings.Flow with SPARK_Mode => Off is
   --  Flow formulas use IEEE arithmetic and elementary functions.
   package N is new Numerics (Real);
   --  SI units: d, d_o in m, dp in Pa, rho in kg/m^3, mu in Pa s, qm in kg/s.
   --  Expansibility is the factor epsilon: 1 for a liquid.
   --  b=d_o/d, om4=1-b^4, h=epsilon*(pi/4)*d_o^2/sqrt(om4),
   --  re(q)=4*q/(pi*d*mu), C(re) is the coefficient of the meter.
   --  qm=h*sqrt(2*dp*rho)*C(re(qm)), found by a fixed point, 100 steps.
   --  Invalid_Input: finite positive d_o, d, then d_o < d, then finite
   --  positive dp, rho, mu, then finite epsilon in (0, 1]. Errors of the
   --  coefficient pass on. No_Value: a nonfinite result.
   --  No_Convergence: no fixed point after 100 steps.
   function Mass_Flow
     (Instrument : Meter; D, D_O, Dp, Rho, Mu, Expansibility : Real)
      return N.Result;
   --  dp=(qm/(C(re(qm))*h))^2/(2*rho), in Pa. The input rules are those of
   --  Mass_Flow with qm in place of dp. Errors of the coefficient pass on.
   function Differential_Pressure
     (Instrument : Meter; D, D_O, Qm, Rho, Mu, Expansibility : Real)
      return N.Result;
end Ricemath_Fluid_Fittings.Flow;
