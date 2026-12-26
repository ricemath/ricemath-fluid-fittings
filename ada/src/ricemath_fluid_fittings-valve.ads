generic
   type Real is digits <>;
package Ricemath_Fluid_Fittings.Valve with SPARK_Mode => Off is
   --  Valve formulas use IEEE arithmetic and elementary functions.
   package N is new Numerics (Real);
   --  Cv is in US gallons per minute per root psi. Kv is in m^3/h per root
   --  bar. K is dimensionless, d is in m.
   --  Invalid_Input: each input finite and greater than 0, in the order of
   --  the signature. No_Value: a nonfinite result.
   --  The four Kv functions are withdrawn: each call gives No_Value with
   --  the reason "withdrawn: no clear free source, see docs/WITHDRAWN.md".
   function Cv_To_Kv (Cv : Real) return N.Result;
   function Kv_To_Cv (Kv : Real) return N.Result;
   function K_To_Kv (K, D : Real) return N.Result;
   function Kv_To_K (Kv, D : Real) return N.Result;
   --  Cv from K: v=sqrt(2 dp/(rho K)) with dp=1 psi and rho=1000 kg/m3,
   --  Cv=v*pi*d^2/4 in gal/min. Checks k, then d.
   function K_To_Cv (K, D : Real) return N.Result;
   --  K=2 dp/(rho v^2), v=Cv gal/min over the pipe area. Checks cv, d.
   function Cv_To_K (Cv, D : Real) return N.Result;
end Ricemath_Fluid_Fittings.Valve;
