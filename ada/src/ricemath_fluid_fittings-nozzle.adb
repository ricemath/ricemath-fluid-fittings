package body Ricemath_Fluid_Fittings.Nozzle
  with SPARK_Mode => Off
is
   --  Nozzle formulas use IEEE arithmetic and elementary functions.
   use N;
   function F (X : Long_Float) return Real renames From_F64;
   function Throat (D, D_O : Real) return Result
   is (if not Is_Finite (D_O) or else D_O <= Zero
       then Invalid ("d_o", Positive_Reason)
       elsif not Is_Finite (D) or else D <= Zero
       then Invalid ("d", Positive_Reason)
       elsif D_O > D
       then Invalid ("d_o", "must not be larger than the other diameter")
       elsif D_O >= D
       then Invalid ("d_o", "must be smaller than the pipe diameter")
       else Checked (D_O / D));
   function Isa_1932_Nozzle_Coefficient (D, D_O, Re_D : Real) return Result
   is (declare
         Check : constant Result := Throat (D, D_O);
       begin
         (if not Check.Success
          then Check
          elsif not Is_Finite (Re_D) or else Re_D <= Zero
          then Invalid ("re_d", Positive_Reason)
          else
            (declare
               B          : constant Real := Check.Value;
               B2         : constant Real := B * B;
               Slope      : constant Real :=
                 F (0.00175) * B2 - F (0.0033) * Powf (B, F (4.15));
               Correction : constant Real :=
                 Slope * Powf (F (1.0e6) / Re_D, F (1.15));
             begin
               Checked
                 (F (0.9900) - F (0.2262) * Powf (B, F (4.1)) - Correction))));
   function Long_Radius_Nozzle_Coefficient (D, D_O, Re_D : Real) return Result
   is (declare
         Check : constant Result := Throat (D, D_O);
       begin
         (if not Check.Success
          then Check
          elsif not Is_Finite (Re_D) or else Re_D <= Zero
          then Invalid ("re_d", Positive_Reason)
          else
            Checked
              (F (0.9965)
               - F (0.00653) * Sqrt (Check.Value * F (1.0e6) / Re_D))));
   function Venturi_Nozzle_Coefficient (D, D_O : Real) return Result
   is (declare
         Check : constant Result := Throat (D, D_O);
       begin
         (if not Check.Success
          then Check
          else
            Checked (F (0.9858) - F (0.196) * Powf (Check.Value, F (4.5)))));
   function Nozzle_Expansibility (D, D_O, P1, P2, Kappa : Real) return Result
   is (declare
         Check : constant Result := Throat (D, D_O);
       begin
         (if not Check.Success
          then Check
          elsif not Is_Finite (P1) or else P1 <= Zero
          then Invalid ("p1", Positive_Reason)
          elsif not Is_Finite (P2) or else P2 <= Zero
          then Invalid ("p2", Positive_Reason)
          elsif P2 > P1
          then Invalid ("p2", "must not be larger than p1")
          elsif not Is_Finite (Kappa) or else Kappa <= One
          then Invalid ("kappa", "must be finite and greater than 1")
          elsif abs (P1 - P2) <= Zero
          then Checked (One)
          else
            (declare
               B    : constant Real := Check.Value;
               B2   : constant Real := B * B;
               B4   : constant Real := B2 * B2;
               Om4  : constant Real :=
                 ((D - D_O) / D) * (((One * B + One) * B + One) * B + One);
               U    : constant Real := (P1 - P2) / P1;
               T    : constant Real := Ln_1p (-U);
               G    : constant Real := Exp (Two * T / Kappa);
               W    : constant Real := -Exp_M1 (T * (Kappa - One) / Kappa);
               Frac : constant Real := Om4 / (One - B4 * G);
             begin
               Checked (Sqrt (Kappa * G / (Kappa - One) * Frac * (W / U))))));
end Ricemath_Fluid_Fittings.Nozzle;
