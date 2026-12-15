package body Ricemath_Fluid_Fittings.Orifice_Plate
  with SPARK_Mode => Off
is
   --  Orifice formulas use IEEE arithmetic and elementary functions.
   use N;
   function F (X : Long_Float) return Real renames From_F64;
   function Positive (Name : String; X : Real) return Result
   is (if Is_Finite (X) and then X > Zero
       then Checked (X)
       else Invalid (Name, Positive_Reason));
   --  The Rust diameter ratio check: finite positive, then d_o <= d.
   function Ratio (D, D_O : Real) return Result
   is (if not Is_Finite (D_O) or else D_O <= Zero
       then Invalid ("d_o", Positive_Reason)
       elsif not Is_Finite (D) or else D <= Zero
       then Invalid ("d", Positive_Reason)
       elsif D_O > D
       then Invalid ("d_o", "must not be larger than the other diameter")
       else Checked (D_O / D));
   Smaller_Reason : constant String :=
     "must be smaller than the pipe diameter";
   --  1-b^4 as (1-b)(1+b+b^2+b^3), Horner, with 1-b=(d-d_o)/d.
   function Gap4 (B, D, D_O : Real) return Real
   is (((D - D_O) / D) * (((One * B + One) * B + One) * B + One));

   function Reader_Harris
     (D, D_O, Re_D : Real; Arrangement : Taps) return Real;
   function Reader_Harris (D, D_O, Re_D : Real; Arrangement : Taps) return Real
   is
      B      : constant Real := D_O / D;
      Square : constant Real := B * B;
      Fourth : constant Real := Square * Square;
      Eighth : constant Real := Fourth * Fourth;
      L1     : constant Real :=
        (case Arrangement is
           when Corner       => Zero,
           when D_And_Half_D => One,
           when Flange       => F (0.0254) / D);
      L2     : constant Real :=
        (case Arrangement is
           when Corner       => Zero,
           when D_And_Half_D => F (0.47),
           when Flange       => F (0.0254) / D);
      A_Term : constant Real := Powf (F (19_000.0) * B / Re_D, F (0.8));
      M2     : constant Real := Two * L2 / ((D - D_O) / D);
      Tap    : constant Real :=
        F (0.043)
        + F (0.080) * Exp (-F (10.0) * L1)
        - F (0.123) * Exp (-F (7.0) * L1);
      Total  : Real := F (0.5961) + F (0.0261) * Square - F (0.216) * Eighth;
   begin
      Total := Total + F (0.000_521) * Powf (F (1.0e6) * B / Re_D, F (0.7));
      Total :=
        Total
        + (F (0.0188) + F (0.0063) * A_Term)
          * Powf (B, F (3.5))
          * Powf (F (1.0e6) / Re_D, F (0.3));
      Total :=
        Total + Tap * (One - F (0.11) * A_Term) * Fourth / Gap4 (B, D, D_O);
      Total :=
        Total
        - F (0.031) * (M2 - F (0.8) * Powf (M2, F (1.1))) * Powf (B, F (1.3));
      if D < F (0.07112) then
         Total :=
           Total + F (0.011) * (F (0.75) - B) * (F (2.8) - D / F (0.0254));
      end if;
      return Total;
   end Reader_Harris;

   function Orifice_Coefficient
     (D, D_O, Re_D : Real; Arrangement : Taps) return Result
   is
      Check : constant Result := Ratio (D, D_O);
   begin
      if not Check.Success then
         return Check;
      elsif D_O >= D then
         return Invalid ("d_o", Smaller_Reason);
      end if;
      declare
         R : constant Result := Positive ("re_d", Re_D);
      begin
         return
           (if R.Success
            then Checked (Reader_Harris (D, D_O, Re_D, Arrangement))
            else R);
      end;
   end Orifice_Coefficient;

   function Orifice_Expansibility (D, D_O, P1, P2, Kappa : Real) return Result
   is
      Check : constant Result := Ratio (D, D_O);
   begin
      if not Check.Success then
         return Check;
      elsif not Is_Finite (P1) or else P1 <= Zero then
         return Invalid ("p1", Positive_Reason);
      elsif not Is_Finite (P2) or else P2 <= Zero then
         return Invalid ("p2", Positive_Reason);
      elsif P2 > P1 then
         return
           Invalid ("p2", "must not be larger than the upstream pressure");
      elsif not Is_Finite (Kappa) or else Kappa <= Zero then
         return Invalid ("kappa", Positive_Reason);
      end if;
      declare
         B      : constant Real := Check.Value;
         Square : constant Real := B * B;
         Fourth : constant Real := Square * Square;
         Eighth : constant Real := Fourth * Fourth;
         U      : constant Real := (P1 - P2) / P1;
         W      : constant Real := -Exp_M1 (Ln_1p (-U) / Kappa);
         Poly   : constant Real :=
           F (0.351) + F (0.256) * Fourth + F (0.93) * Eighth;
      begin
         return Checked (One - Poly * W);
      end;
   end Orifice_Expansibility;

   --  Q=sqrt(1-b^4+(c*b^2)^2) and Cb=c*b^2 in the stable form.
   function Root (D, D_O, C : Real; Cb : out Real; Gap : out Real) return Real;
   function Root (D, D_O, C : Real; Cb : out Real; Gap : out Real) return Real
   is
      B : constant Real := D_O / D;
   begin
      Cb := C * (B * B);
      Gap := Gap4 (B, D, D_O);
      return Sqrt (Gap + Cb * Cb);
   end Root;

   function Orifice_Pressure_Loss (D, D_O, C, Dp : Real) return Result is
      Check      : constant Result := Ratio (D, D_O);
      Cb, Gap, Q : Real;
   begin
      if not Check.Success then
         return Check;
      elsif not Is_Finite (C) or else C <= Zero then
         return Invalid ("c", Positive_Reason);
      elsif not Is_Finite (Dp) or else Dp < Zero then
         return Invalid ("dp", Nonnegative_Reason);
      end if;
      Q := Root (D, D_O, C, Cb, Gap);
      return Checked (Gap / ((Q + Cb) * (Q + Cb)) * Dp);
   end Orifice_Pressure_Loss;

   function Orifice_Loss_Coefficient (D, D_O, C : Real) return Result is
      Check         : constant Result := Ratio (D, D_O);
      Cb, Gap, Q, G : Real;
   begin
      if not Check.Success then
         return Check;
      elsif not Is_Finite (C) or else C <= Zero then
         return Invalid ("c", Positive_Reason);
      end if;
      Q := Root (D, D_O, C, Cb, Gap);
      G := Gap / ((Q + Cb) * Cb);
      return Checked (G * G);
   end Orifice_Loss_Coefficient;

   function Orifice_Quarter_Circle_Coefficient (D, D_O : Real) return Result is
      Check : constant Result := Ratio (D, D_O);
   begin
      if not Check.Success then
         return Check;
      elsif D_O >= D then
         return Invalid ("d_o", Smaller_Reason);
      end if;
      declare
         B : constant Real := Check.Value;
      begin
         return
           Checked
             (((F (1.5084) * B - F (1.16158)) * B + F (0.3309))
              * B
              + F (0.73823));
      end;
   end Orifice_Quarter_Circle_Coefficient;

   function Orifice_Coefficient_From_Loss (D, D_O, K : Real) return Result is
      Check : constant Result := Ratio (D, D_O);
   begin
      if not Check.Success then
         return Check;
      elsif D_O >= D then
         return Invalid ("d_o", Smaller_Reason);
      elsif not Is_Finite (K) or else K <= Zero then
         return Invalid ("k", Positive_Reason);
      end if;
      declare
         B      : constant Real := Check.Value;
         Square : constant Real := B * B;
         Fourth : constant Real := Square * Square;
      begin
         return
           Checked (Sqrt (Gap4 (B, D, D_O) / (Fourth * (K + Two * Sqrt (K)))));
      end;
   end Orifice_Coefficient_From_Loss;
end Ricemath_Fluid_Fittings.Orifice_Plate;
