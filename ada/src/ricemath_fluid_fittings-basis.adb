package body Ricemath_Fluid_Fittings.Basis
  with SPARK_Mode => Off
is
   --  Basis conversions require IEEE floating-point arithmetic.
   use N;
   type Domain is (Nonnegative, Positive_Only, Finite_Only);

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

   function Check (Name : String; X : Real; Rule : Domain) return Result;
   function Check (Name : String; X : Real; Rule : Domain) return Result is
      Valid : constant Boolean := Is_Finite (X);
   begin
      case Rule is
         when Nonnegative   =>
            if not Valid or else X < Zero then
               return Invalid (Name, "must be finite and at least 0");
            end if;

         when Positive_Only =>
            if not Valid or else X <= Zero then
               return Invalid (Name, "must be finite and greater than 0");
            end if;

         when Finite_Only   =>
            if not Valid then
               return Invalid (Name, "must be finite");
            end if;
      end case;
      return (Success => True, Value => Zero, others => <>);
   end Check;

   function Change_K_Basis (K1, D1, D2 : Real) return Result is
      C    : Result;
      R, S : Real;
   begin
      C := Check ("k1", K1, Nonnegative);
      if not C.Success then
         return C;
      end if;
      C := Check ("d1", D1, Positive_Only);
      if not C.Success then
         return C;
      end if;
      C := Check ("d2", D2, Positive_Only);
      if not C.Success then
         return C;
      end if;
      R := D2 / D1;
      S := R * R;
      return Checked (K1 * (S * S));
   exception
      when Constraint_Error =>
         return No_Result;
   end Change_K_Basis;

   function Pressure_Drop (K, Rho, V : Real) return Result is
      C : Result;
   begin
      C := Check ("k", K, Nonnegative);
      if not C.Success then
         return C;
      end if;
      C := Check ("rho", Rho, Positive_Only);
      if not C.Success then
         return C;
      end if;
      C := Check ("v", V, Finite_Only);
      if not C.Success then
         return C;
      end if;
      return Checked (K * Rho * (V * V) * Half);
   exception
      when Constraint_Error =>
         return No_Result;
   end Pressure_Drop;

   function K_From_Pressure_Drop (Dp, Rho, V : Real) return Result is
      C : Result;
   begin
      C := Check ("dp", Dp, Nonnegative);
      if not C.Success then
         return C;
      end if;
      C := Check ("rho", Rho, Positive_Only);
      if not C.Success then
         return C;
      end if;
      C := Check ("v", V, Finite_Only);
      if not C.Success then
         return C;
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
