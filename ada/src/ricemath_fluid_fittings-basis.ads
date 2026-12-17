generic
   type Real is digits <>;
package Ricemath_Fluid_Fittings.Basis with SPARK_Mode => Off is
   --  Basis conversions require IEEE floating-point arithmetic.
   package N is new Numerics (Real);

   --  K2 = K1 * (D2 / D1)^4, dimensionless. Diameters share a length unit.
   --  Invalid_Input: K1 must be finite and nonnegative, then D1 and D2
   --  must be finite and positive. No_Value: a nonfinite result.
   function Change_K_Basis (K1, D1, D2 : Real) return N.Result;

   --  Dp = K * Rho * V^2 / 2 in Pa; Rho is kg/m^3 and V is m/s.
   --  Invalid_Input: K must be finite and nonnegative, then Rho finite
   --  and positive, then V finite. Both velocity signs and zero are valid.
   --  No_Value: a nonfinite result.
   function Pressure_Drop (K, Rho, V : Real) return N.Result;

   --  K = 2 * Dp / (Rho * V^2), dimensionless; Dp is Pa, Rho kg/m^3,
   --  and V m/s. Invalid_Input: Dp must be finite and nonnegative, then
   --  Rho finite and positive, then V finite and nonzero (either sign).
   --  No_Value: a nonfinite result.
   function K_From_Pressure_Drop (Dp, Rho, V : Real) return N.Result;
end Ricemath_Fluid_Fittings.Basis;
