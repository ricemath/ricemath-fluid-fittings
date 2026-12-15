package body Ricemath_Fluid_Fittings.Entrance
  with SPARK_Mode => Off
is
   --  Entrance formulas need IEEE arithmetic and elementary functions.
   use N;
   function F (X : Long_Float) return Real renames From_F64;
   function Entrance_Sharp return Real
   is (F (0.57));
   function Exit_Normal return Real
   is (One);
   function Lengths (D, L : Real; Name : String) return Result
   is (if not Is_Finite (D) or else D <= Zero
       then Invalid ("d", Positive_Reason)
       elsif not Is_Finite (L) or else L < Zero
       then Invalid (Name, Nonnegative_Reason)
       else Checked (Zero));
   function Entrance_Rounded (D, Rc : Real) return Result is
      Check                  : constant Result := Lengths (D, Rc, "rc");
      R, Gap, S, S2, L1, Lam : Real;
   begin
      if not Check.Success then
         return Check;
      elsif Rc / D > One then
         return Checked (F (0.03));
      end if;
      R := Rc / D;
      Gap := One - R;
      S := F (0.30) * Gap / (One + Sqrt (R)) + F (0.70) * Gap;
      S2 := S * S;
      L1 := F (0.622) * (S2 * S2);
      Lam := One + L1;
      return
        Checked (F (0.0696) * (One - F (0.569) * R) * Lam * Lam + L1 * L1);
   end Entrance_Rounded;
   function Entrance_Angled (Angle : Real) return Result
   is (if not Is_Finite (Angle) or else Angle <= Zero or else Angle > F (90.0)
       then Invalid ("angle", "must be finite, greater than 0 and at most 90")
       else
         (declare
            C : constant Real := Cos (Angle * Pi / F (180.0));
          begin
            Checked (F (0.57) + C * (F (0.30) + F (0.20) * C))));
   function Bevel (D, D_O, L, Angle : Real; Orifice : Boolean) return Result;
   function Bevel (D, D_O, L, Angle : Real; Orifice : Boolean) return Result is
      Check                               : constant Result :=
        Lengths (D, L, "l");
      T, G, Cb, Expo, L1, Lam, Difference : Real;
   begin
      if Orifice and then (not Is_Finite (D_O) or else D_O <= Zero) then
         return Invalid ("d_o", Positive_Reason);
      elsif not Is_Finite (D) or else D <= Zero then
         return Invalid ("d", Positive_Reason);
      elsif Orifice and then D_O > D then
         return Invalid ("d_o", "must not be larger than the other diameter");
      elsif not Check.Success then
         return Check;
      elsif not Is_Finite (Angle) or else Angle < Zero or else Angle > F (90.0)
      then
         return Invalid ("angle", "must be finite and from 0 to 90 degrees");
      end if;
      T := L / D_O;
      G := Angle / F (90.0);
      Cb := (One - G) * Powf (G, One / (One + T));
      Expo := (One - Powf (T, F (0.25))) / Two;
      L1 :=
        (if Orifice
         then F (0.622) * (One - Cb * Powf (T, Expo))
         else F (0.622) * (One - F (1.5) * Cb * Powf (T, Expo)));
      Lam := One + L1;
      Difference := (if Orifice then Lam - (D_O / D) * (D_O / D) else L1);
      return
        Checked
          (F (0.0696) * (One - Cb * T) * Lam * Lam + Difference * Difference);
   end Bevel;
   function Entrance_Beveled (D, L, Angle : Real) return Result
   is (Bevel (D, D, L, Angle, False));
   function Entrance_Beveled_Orifice (D, D_O, L, Angle : Real) return Result
   is (Bevel (D, D_O, L, Angle, True));
   function Entrance_Distance (D, T : Real) return Result is
      Check : constant Result := Lengths (D, T, "t");
      R     : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      R := T / D;
      if R > F (0.05) then
         return Checked (F (0.57));
      end if;
      return
        Checked (F (1.12) + R * (F (-22.0) + R * (F (216.0) + F (80.0) * R)));
   end Entrance_Distance;
end Ricemath_Fluid_Fittings.Entrance;
