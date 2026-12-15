package body Ricemath_Fluid_Fittings.Basis
  with SPARK_Mode => Off
is
   --  Basis conversions require IEEE floating-point arithmetic.
   use N;
   Finite_Reason : constant String := "must be finite";
   function Change_K_Basis (K1, D1, D2 : Real) return Result is
   begin
      return
        (if not Is_Finite (K1) or else K1 < Zero
         then Invalid ("k1", Nonnegative_Reason)
         elsif not Is_Finite (D1) or else D1 <= Zero
         then Invalid ("d1", Positive_Reason)
         elsif not Is_Finite (D2) or else D2 <= Zero
         then Invalid ("d2", Positive_Reason)
         else
           (declare
              R : constant Real := D2 / D1;
              S : constant Real := R * R;
            begin
              Checked (K1 * (S * S))));
   exception
      when Constraint_Error =>
         return No_Result;
   end Change_K_Basis;

   function Pressure_Drop (K, Rho, V : Real) return Result is
   begin
      return
        (if not Is_Finite (K) or else K < Zero
         then Invalid ("k", Nonnegative_Reason)
         elsif not Is_Finite (Rho) or else Rho <= Zero
         then Invalid ("rho", Positive_Reason)
         elsif not Is_Finite (V)
         then Invalid ("v", Finite_Reason)
         else Checked (K * Rho * (V * V) * Half));
   exception
      when Constraint_Error =>
         return No_Result;
   end Pressure_Drop;

   function K_From_Pressure_Drop (Dp, Rho, V : Real) return Result is
   begin
      return
        (if not Is_Finite (Dp) or else Dp < Zero
         then Invalid ("dp", Nonnegative_Reason)
         elsif not Is_Finite (Rho) or else Rho <= Zero
         then Invalid ("rho", Positive_Reason)
         elsif not Is_Finite (V)
         then Invalid ("v", Finite_Reason)
         elsif abs V <= Zero
         then Invalid ("v", "must not be 0")
         else Checked (Dp * Two / (Rho * (V * V))));
   exception
      when Constraint_Error =>
         return No_Result;
   end K_From_Pressure_Drop;
end Ricemath_Fluid_Fittings.Basis;
