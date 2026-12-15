generic
   type Real is digits <>;
package Ricemath_Fluid_Fittings.Diffuser with SPARK_Mode => Off is
   --  Diffuser formulas need IEEE arithmetic and elementary functions.
   package N is new Numerics (Real);
   --  All K use inlet velocity; lengths share a unit; angles use degrees.
   --  Invalid_Input: finite positive d1, d2, d1<=d2, then other inputs.
   --  No_Value: nonfinite result. om(n)=((d2-d1)/d2)*sum(b^i), b=d1/d2.
   --  e=om(2)^2, h=angle*pi/360, fr=fd*om(4)/(8*sin(h)).
   --  K=8.30*tan(h)^1.75*e+fr for angle<=20; otherwise g*e+fr
   --  through 60 degrees, then g*e. For 20<angle<=60:
   --  g=1.366*sqrt(sin((angle-15)*pi/90))-0.170, minus
   --  3.28*(0.0625-b^4)*sqrt((angle-20)/40) when b<=0.5.
   --  Above 60: g=1.205-0.20*sqrt((angle-60)/120) for b>0.5;
   --  otherwise g=1.205-3.28*(0.0625-b^4)-12.8*b^6*sqrt((angle-60)/120).
   --  Errors: diameter rules, finite angle in (0,180], finite fd>=0.
   function Diffuser_Conical (D1, D2, Angle, Fd : Real) return N.Result;
   --  t=l/d1; phi=1.01-0.624*t+0.30*t^2-0.074*t^3+0.0070*t^4;
   --  K=phi*(1.43-1.3*b*b)*om(2)^2. Errors: diameters, finite l>=0.
   function Diffuser_Curved (D1, D2, L : Real) return N.Result;
   --  z=(d2-d1)/(1.2*l); K=0.20*fd1*l/d1
   --  +fd1*1.2*l*sqrt(1+z*z)/(8*d2)+0.20*fd2*(l/d2)*b^4.
   --  Errors: diameters, d1<d2, finite l>0, finite fd1,fd2>=0 (Darcy).
   function Diffuser_Pipe_Reducer (D1, D2, L, Fd1, Fd2 : Real) return N.Result;
end Ricemath_Fluid_Fittings.Diffuser;
