generic
   type Real is digits <>;
package Ricemath_Fluid_Fittings.Valve with SPARK_Mode => Off is
   --  Valve formulas use IEEE arithmetic and elementary functions.
   package N is new Numerics (Real);
   --  Cv is in US gallons per minute per root psi. Kv is in m^3/h per root
   --  bar. K is dimensionless, d is in m. c=kv per cv, a=900*pi.
   --  Invalid_Input: each input finite and greater than 0, in the order of
   --  the signature. No_Value: a nonfinite result.
   --  Kv=Cv*c.
   function Cv_To_Kv (Cv : Real) return N.Result;
   --  Cv=Kv/c.
   function Kv_To_Cv (Kv : Real) return N.Result;
   --  Kv=a*d^2*sqrt(200/k).
   function K_To_Kv (K, D : Real) return N.Result;
   --  K=200*(a*d^2/kv)^2.
   function Kv_To_K (Kv, D : Real) return N.Result;
   --  Cv=Kv/c with Kv from K_To_Kv. Errors of K_To_Kv pass on.
   function K_To_Cv (K, D : Real) return N.Result;
   --  K from Kv=Cv*c, then Kv_To_K. Checks cv, then d.
   function Cv_To_K (Cv, D : Real) return N.Result;
end Ricemath_Fluid_Fittings.Valve;
