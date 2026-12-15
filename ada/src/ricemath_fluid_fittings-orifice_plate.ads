generic
   type Real is digits <>;
package Ricemath_Fluid_Fittings.Orifice_Plate with SPARK_Mode => Off is
   --  Orifice formulas use IEEE arithmetic and elementary functions.
   package N is new Numerics (Real);
   --  b=d_o/d. Lengths in m, pressures in Pa, re_d the pipe Reynolds number.
   --  Invalid_Input: finite positive d_o, then d, then d_o <= d, then d_o < d.
   --  Then finite positive re_d. No_Value: a nonfinite result.
   --  C=0.5961+0.0261*b^2-0.216*b^8+0.000521*(1e6*b/re_d)^0.7
   --  +(0.0188+0.0063*A)*b^3.5*(1e6/re_d)^0.3
   --  +(0.043+0.08*exp(-10*L1)-0.123*exp(-7*L1))*(1-0.11*A)*b^4/(1-b^4)
   --  -0.031*(M-0.8*M^1.1)*b^1.3, A=(19000*b/re_d)^0.8, M=2*L2/(1-b);
   --  plus 0.011*(0.75-b)*(2.8-d/0.0254) only when d < 0.07112.
   function Orifice_Coefficient
     (D, D_O, Re_D : Real; Arrangement : Taps) return N.Result;
   --  eps=1-(0.351+0.256*b^4+0.93*b^8)*w, w=-exp_m1(ln_1p(-u)/kappa),
   --  u=(p1-p2)/p1. Errors: diameter rules, finite positive p1, p2,
   --  p2 <= p1, then finite positive kappa. Equal pressures give one.
   function Orifice_Expansibility
     (D, D_O, P1, P2, Kappa : Real) return N.Result;
   --  Loss=(1-b^4)/(q+C*b^2)^2*Dp in Pa, q=sqrt(1-b^4+(C*b^2)^2).
   --  Errors: diameter rules (d_o <= d), finite positive c, finite dp >= 0.
   function Orifice_Pressure_Loss (D, D_O, C, Dp : Real) return N.Result;
   --  K=(g)^2, g=(1-b^4)/((q+C*b^2)*C*b^2), referred to the pipe velocity.
   --  Errors: diameter rules (d_o <= d), then finite positive c.
   function Orifice_Loss_Coefficient (D, D_O, C : Real) return N.Result;
   --  C=((1.5084*b-1.16158)*b+0.3309)*b+0.73823, dimensionless.
   --  Errors: diameter rules, then d_o < d.
   function Orifice_Quarter_Circle_Coefficient (D, D_O : Real) return N.Result;
   --  C=sqrt((1-b^4)/(b^4*(k+2*sqrt(k)))), the inverse of the loss K.
   --  Errors: diameter rules, d_o < d, then finite positive k.
   function Orifice_Coefficient_From_Loss (D, D_O, K : Real) return N.Result;
end Ricemath_Fluid_Fittings.Orifice_Plate;
