generic
   type Real is digits <>;
package Ricemath_Fluid_Fittings.Contraction with SPARK_Mode => Off is
   --  Contraction formulas require IEEE arithmetic and elementary functions.
   package N is new Numerics (Real);
   --  All K values are dimensionless and use outlet velocity. Lengths use
   --  one unit; angles are full cone angles in degrees; fd is Darcy friction.
   --  All calls check finite positive d2, then d1, then d2 <= d1.
   --  Invalid_Input names the first bad argument; No_Value is nonfinite K.
   --  With b=d2/d1, om(n)=((d1-d2)/d1)*(1+b+...+b^(n-1)),
   --  m=0.215*om(2)+0.785*om(5), K(lead,l1)=lead*om(5)*(1+l1)^2+l1^2.

   --  K=K(0.0696,0.622*m). Errors: diameter rules above.
   function Contraction_Sudden (D1, D2 : Real) return N.Result;

   --  r=rc/d2, q=(1-r)/(1+sqrt(r)), s=0.30*q+0.70*(1-r),
   --  l1=0.622*s^4*m; K=K(0.0696*(1-0.569*r)*((1-b)+b*q),l1).
   --  Errors: diameter rules, then finite rc in [0,d2].
   function Contraction_Rounded (D1, D2, Rc : Real) return N.Result;

   --  sh=sin(angle*pi/360), l1=0.622*(angle/180)^0.8*m;
   --  K=K(0.0696*sh,l1)+fd*om(4)/(8*sh).
   --  Errors: diameter rules, then finite angle in (0,180], then fd >= 0.
   function Contraction_Conical (D1, D2, Angle, Fd : Real) return N.Result;

   --  h=angle*pi/360, cb=(l/d2)*2*b*tan(h)/(1-b),
   --  l1=0.622*(1+cb*((angle/180)^0.8-1))*m;
   --  K=K(0.0696*(1+cb*(sin(h)-1)),l1). Equal diameters give zero.
   --  Errors: diameter rules, then finite l >= 0, then angle in (0,180).
   function Contraction_Beveled (D1, D2, L, Angle : Real) return N.Result;
end Ricemath_Fluid_Fittings.Contraction;
