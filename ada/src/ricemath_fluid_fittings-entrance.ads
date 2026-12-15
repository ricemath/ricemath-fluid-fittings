generic
   type Real is digits <>;
package Ricemath_Fluid_Fittings.Entrance with SPARK_Mode => Off is
   --  Entrance formulas need IEEE arithmetic and elementary functions.
   package N is new Numerics (Real);
   --  K is dimensionless, on pipe velocity (or d_o velocity for orifice).
   --  Lengths share a unit; angles use degrees. No_Value: nonfinite result.
   --  K=0.57. No inputs or errors.
   function Entrance_Sharp return Real;
   --  r=rc/d; s=0.30*(1-r)/(1+sqrt(r))+0.70*(1-r); l1=0.622*s^4;
   --  K=0.0696*(1-0.569*r)*(1+l1)^2+l1^2; r>1: K=0.03.
   --  Invalid_Input: finite d>0, then finite rc>=0.
   function Entrance_Rounded (D, Rc : Real) return N.Result;
   --  c=cos(angle*pi/180); K=0.57+c*(0.30+0.20*c).
   --  Invalid_Input: finite angle in (0,90].
   function Entrance_Angled (Angle : Real) return N.Result;
   --  x=l/d; a=angle/90; cb=(1-a)*a^(1/(1+x));
   --  l1=0.622*(1-1.5*cb*x^((1-x^0.25)/2));
   --  K=0.0696*(1-cb*x)*(1+l1)^2+l1^2.
   --  Invalid_Input: finite d>0, l>=0, angle in [0,90], in that order.
   function Entrance_Beveled (D, L, Angle : Real) return N.Result;
   --  t=l/d_o; g=angle/90; cb=(1-g)*g^(1/(1+t));
   --  lam=1+0.622*(1-cb*t^((1-t^0.25)/2)); b=d_o/d;
   --  K=0.0696*(1-cb*t)*lam^2+(lam-b*b)^2.
   --  Invalid_Input: finite d_o>0, d>0, d_o<=d, l>=0, angle in [0,90].
   function Entrance_Beveled_Orifice (D, D_O, L, Angle : Real) return N.Result;
   --  r=t/d; K=1.12+r*(-22+r*(216+80*r)); r>0.05: K=0.57.
   --  Invalid_Input: finite d>0, then finite t>=0.
   function Entrance_Distance (D, T : Real) return N.Result;
   --  K=1 for reservoir discharge. No inputs or errors.
   function Exit_Normal return Real;
end Ricemath_Fluid_Fittings.Entrance;
