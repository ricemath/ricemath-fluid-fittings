package body Ricemath_Fluid_Fittings.Diffuser
  with SPARK_Mode => Off
is
   --  Diffuser formulas need IEEE arithmetic and elementary functions.
   use N;
   function F (X : Long_Float) return Real renames From_F64;
   function Diameters (D1, D2 : Real) return Result
   is (if not Is_Finite (D1) or else D1 <= Zero
       then Invalid ("d1", Positive_Reason)
       elsif not Is_Finite (D2) or else D2 <= Zero
       then Invalid ("d2", Positive_Reason)
       elsif D1 > D2
       then Invalid ("d1", "must not be larger than the other diameter")
       else Checked (Zero));
   function Om (D1, D2 : Real; Power : Positive) return Real;
   function Om (D1, D2 : Real; Power : Positive) return Real is
      Sum : Real := One;
   begin
      for I in 1 .. Power - 1 loop
         Sum := Sum * (D1 / D2) + One;
      end loop;
      return ((D2 - D1) / D2) * Sum;
   end Om;
   function Diffuser_Conical (D1, D2, Angle, Fd : Real) return Result is
      Check                        : constant Result := Diameters (D1, D2);
      B, B2, B4, E, H, Fr, G, Root : Real;
   begin
      if not Check.Success then
         return Check;
      elsif not Is_Finite (Angle)
        or else Angle <= Zero
        or else Angle > F (180.0)
      then
         return Invalid ("angle", Angle_Reason);
      elsif not Is_Finite (Fd) or else Fd < Zero then
         return Invalid ("fd", Nonnegative_Reason);
      end if;
      B := D1 / D2;
      B2 := B * B;
      B4 := B2 * B2;
      E := Om (D1, D2, 2) * Om (D1, D2, 2);
      H := Angle * Pi / F (360.0);
      Fr := Fd * Om (D1, D2, 4) / (F (8.0) * Sin (H));
      if Angle <= F (20.0) then
         return Checked (F (8.30) * Powf (Tan (H), F (1.75)) * E + Fr);
      elsif Angle <= F (60.0) then
         G :=
           F (1.366)
           * Sqrt (Sin ((Angle - F (15.0)) * Pi / F (90.0)))
           - F (0.170);
         if B <= Half then
            G :=
              G
              - F (3.28)
                * (F (0.0625) - B4)
                * Sqrt ((Angle - F (20.0)) / F (40.0));
         end if;
         return Checked (G * E + Fr);
      end if;
      Root := Sqrt ((Angle - F (60.0)) / F (120.0));
      G :=
        (if B <= Half
         then
           F (1.205)
           - F (3.28) * (F (0.0625) - B4)
           - F (12.8) * (B4 * B2) * Root
         else F (1.205) - F (0.20) * Root);
      return Checked (G * E);
   end Diffuser_Conical;
   function Diffuser_Curved (D1, D2, L : Real) return Result
   is (declare
         Check : constant Result := Diameters (D1, D2);
       begin
         (if not Check.Success
          then Check
          elsif not Is_Finite (L) or else L < Zero
          then Invalid ("l", Nonnegative_Reason)
          else
            (declare
               T   : constant Real := L / D1;
               T2  : constant Real := T * T;
               Phi : constant Real :=
                 F (1.01)
                 - F (0.624) * T
                 + F (0.30) * T2
                 - F (0.074) * T2 * T
                 + F (0.0070) * T2 * T2;
             begin
               Checked
                 (Phi
                  * (F (1.43) - F (1.3) * (D1 / D2) * (D1 / D2))
                  * Om (D1, D2, 2)
                  * Om (D1, D2, 2)))));
   function Diffuser_Pipe_Reducer (D1, D2, L, Fd1, Fd2 : Real) return Result
   is (declare
         Check : constant Result := Diameters (D1, D2);
       begin
         (if not Check.Success
          then Check
          elsif D1 = D2
          then Invalid ("d1", "must be smaller than the other diameter")
          elsif not Is_Finite (L) or else L <= Zero
          then Invalid ("l", Positive_Reason)
          elsif not Is_Finite (Fd1) or else Fd1 < Zero
          then Invalid ("fd1", Nonnegative_Reason)
          elsif not Is_Finite (Fd2) or else Fd2 < Zero
          then Invalid ("fd2", Nonnegative_Reason)
          else
            (declare
               Z  : constant Real := (D2 - D1) / (F (1.2) * L);
               B2 : constant Real := (D1 / D2) * (D1 / D2);
             begin
               Checked
                 (F (0.20)
                  * Fd1
                  * L
                  / D1
                  + Fd1 * F (1.2) * L * Sqrt (One + Z * Z) / (F (8.0) * D2)
                  + F (0.20) * Fd2 * (L / D2) * B2 * B2))));
end Ricemath_Fluid_Fittings.Diffuser;
