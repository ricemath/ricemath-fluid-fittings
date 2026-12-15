package body Ricemath_Fluid_Fittings.Basis
  with SPARK_Mode => Off
is
   --  Basis conversions require IEEE floating-point arithmetic.
   use N;
   Nonnegative_Reason : constant String := "must be finite and at least 0";
   Positive_Reason    : constant String := "must be finite and greater than 0";
   Finite_Reason      : constant String := "must be finite";

   function Invalid (Name, Reason : String) return Result;
   function Invalid (Name, Reason : String) return Result is
   begin
      return
        (False,
         Invalid_Input,
         Name'Length,
         Reason'Length,
         (Invalid_Input, Name'Length, Reason'Length, Reason, Name));
   end Invalid;

   function No_Result return Result;
   function No_Result return Result is
      Reason : constant String :=
        "the result is not a finite value of the type";
   begin
      return
        (False,
         No_Value,
         0,
         Reason'Length,
         (No_Value, 0, Reason'Length, Reason));
   end No_Result;

   function Checked (X : Real) return Result;
   function Checked (X : Real) return Result is
   begin
      if not Is_Finite (X) then
         return No_Result;
      end if;
      return (Success => True, Value => X, others => <>);
   end Checked;

   function Change_K_Basis (K1, D1, D2 : Real) return Result is
      R, S : Real;
   begin
      if not Is_Finite (K1) or else K1 < Zero then
         return Invalid ("k1", Nonnegative_Reason);
      end if;
      if not Is_Finite (D1) or else D1 <= Zero then
         return Invalid ("d1", Positive_Reason);
      end if;
      if not Is_Finite (D2) or else D2 <= Zero then
         return Invalid ("d2", Positive_Reason);
      end if;
      R := D2 / D1;
      S := R * R;
      return Checked (K1 * (S * S));
   exception
      when Constraint_Error =>
         return No_Result;
   end Change_K_Basis;

   function Pressure_Drop (K, Rho, V : Real) return Result is
   begin
      if not Is_Finite (K) or else K < Zero then
         return Invalid ("k", Nonnegative_Reason);
      end if;
      if not Is_Finite (Rho) or else Rho <= Zero then
         return Invalid ("rho", Positive_Reason);
      end if;
      if not Is_Finite (V) then
         return Invalid ("v", Finite_Reason);
      end if;
      return Checked (K * Rho * (V * V) * Half);
   exception
      when Constraint_Error =>
         return No_Result;
   end Pressure_Drop;

   function K_From_Pressure_Drop (Dp, Rho, V : Real) return Result is
   begin
      if not Is_Finite (Dp) or else Dp < Zero then
         return Invalid ("dp", Nonnegative_Reason);
      end if;
      if not Is_Finite (Rho) or else Rho <= Zero then
         return Invalid ("rho", Positive_Reason);
      end if;
      if not Is_Finite (V) then
         return Invalid ("v", Finite_Reason);
      end if;
      if abs V <= Zero then
         return Invalid ("v", "must not be 0");
      end if;
      return Checked (Dp * Two / (Rho * (V * V)));
   exception
      when Constraint_Error =>
         return No_Result;
   end K_From_Pressure_Drop;
end Ricemath_Fluid_Fittings.Basis;
