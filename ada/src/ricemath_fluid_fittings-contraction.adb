with Ada.Numerics;

package body Ricemath_Fluid_Fittings.Contraction
  with SPARK_Mode => Off
is
   --  Contraction formulas require IEEE arithmetic and elementary functions.
   use N;
   Positive_Reason    : constant String := "must be finite and greater than 0";
   Nonnegative_Reason : constant String := "must be finite and at least 0";
   Angle_Reason       : constant String :=
     "must be finite, greater than 0 and at most 180";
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
      return (True, No_Value, 0, 0, X);
   end Checked;

   function Diameters (D1, D2 : Real) return Result;
   function Diameters (D1, D2 : Real) return Result is
   begin
      if not Is_Finite (D2) or else D2 <= Zero then
         return Invalid ("d2", Positive_Reason);
      end if;
      if not Is_Finite (D1) or else D1 <= Zero then
         return Invalid ("d1", Positive_Reason);
      end if;
      if D2 > D1 then
         return Invalid ("d2", "must not be larger than the other diameter");
      end if;
      return Checked (Zero);
   end Diameters;
   function Om (D1, D2 : Real; Power : Positive) return Real;
   function Om (D1, D2 : Real; Power : Positive) return Real is
      Beta : constant Real := D2 / D1;
      Gap  : constant Real := (D1 - D2) / D1;
      Sum  : Real := One;
   begin
      for I in 1 .. Power - 1 loop
         Sum := Sum * Beta + One;
      end loop;
      return Gap * Sum;
   end Om;
   function M (D1, D2 : Real) return Real
   is (From_F64 (0.215) * Om (D1, D2, 2) + From_F64 (0.785) * Om (D1, D2, 5));
   function K_Of (Lead, Om5, L1 : Real) return Real
   is (declare
         Lam : constant Real := One + L1;
       begin
         Lead * Om5 * Lam * Lam + L1 * L1);

   function Contraction_Sudden (D1, D2 : Real) return Result is
      Check : constant Result := Diameters (D1, D2);
   begin
      if not Check.Success then
         return Check;
      end if;
      return
        Checked
          (K_Of
             (From_F64 (0.0696),
              Om (D1, D2, 5),
              From_F64 (0.622) * M (D1, D2)));
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return No_Result;
   end Contraction_Sudden;

   function Contraction_Rounded (D1, D2, Rc : Real) return Result is
      Check                                 : constant Result :=
        Diameters (D1, D2);
      R, Gap, Q, S, S2, L1, W, Factor, Lead : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      if not Is_Finite (Rc) or else Rc < Zero then
         return Invalid ("rc", Nonnegative_Reason);
      end if;
      if Rc > D2 then
         return Invalid ("rc", "rc / d2 must be at most 1");
      end if;
      R := Rc / D2;
      Gap := One - R;
      Q := Gap / (One + Sqrt (R));
      S := From_F64 (0.30) * Q + From_F64 (0.70) * Gap;
      S2 := S * S;
      L1 := From_F64 (0.622) * (S2 * S2) * M (D1, D2);
      W := (D1 - D2) / D1 + (D2 / D1) * Q;
      Factor := One - From_F64 (0.569) * R;
      Lead := From_F64 (0.0696) * Factor * W;
      return Checked (K_Of (Lead, Om (D1, D2, 5), L1));
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return No_Result;
   end Contraction_Rounded;

   function Contraction_Conical (D1, D2, Angle, Fd : Real) return Result is
      Check            : constant Result := Diameters (D1, D2);
      Sh, L1, Friction : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      if not Is_Finite (Angle)
        or else Angle <= Zero
        or else Angle > From_F64 (180.0)
      then
         return Invalid ("angle", Angle_Reason);
      end if;
      if not Is_Finite (Fd) or else Fd < Zero then
         return Invalid ("fd", Nonnegative_Reason);
      end if;
      Sh := Sin (Angle * Pi / From_F64 (360.0));
      L1 :=
        From_F64 (0.622)
        * Powf (Angle / From_F64 (180.0), From_F64 (0.8))
        * M (D1, D2);
      Friction := Fd * Om (D1, D2, 4) / (From_F64 (8.0) * Sh);
      return
        Checked (K_Of (From_F64 (0.0696) * Sh, Om (D1, D2, 5), L1) + Friction);
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return No_Result;
   end Contraction_Conical;

   function Contraction_Beveled (D1, D2, L, Angle : Real) return Result is
      Check                  : constant Result := Diameters (D1, D2);
      H, Cb, Power, L1, Lead : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      if not Is_Finite (L) or else L < Zero then
         return Invalid ("l", Nonnegative_Reason);
      end if;
      if not Is_Finite (Angle)
        or else Angle <= Zero
        or else Angle >= From_F64 (180.0)
      then
         return
           Invalid ("angle", "must be finite, greater than 0 and below 180");
      end if;
      if D2 = D1 then
         return Checked (Zero);
      end if;
      H := Angle * Pi / From_F64 (360.0);
      Cb := (L / D2) * Two * (D2 / D1) * Tan (H) / ((D1 - D2) / D1);
      Power := Powf (Angle / From_F64 (180.0), From_F64 (0.8));
      L1 := From_F64 (0.622) * (One + Cb * (Power - One)) * M (D1, D2);
      Lead := From_F64 (0.0696) * (One + Cb * (Sin (H) - One));
      return Checked (K_Of (Lead, Om (D1, D2, 5), L1));
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return No_Result;
   end Contraction_Beveled;
end Ricemath_Fluid_Fittings.Contraction;
