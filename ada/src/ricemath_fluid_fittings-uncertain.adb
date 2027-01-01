package body Ricemath_Fluid_Fittings.Uncertain
  with SPARK_Mode => Off
is
   use N;

   function K (X : Real) return Dual
   is (V => X, D => Zeros);

   function Grad (V : Real; G : Vector) return Dual
   is (V => V, D => G);

   function Vars (X : Vector) return Duals is
      R : Duals := [others => (V => 0.0, D => Zeros)];
   begin
      for I in X'Range loop
         R (I) := (V => X (I), D => Zeros);
         R (I).D (I) := 1.0;
      end loop;
      return R;
   end Vars;

   function Chain (A : Dual; F, Df : Real) return Dual is
      R : Dual := (V => F, D => A.D);
   begin
      for I in R.D'Range loop
         R.D (I) := R.D (I) * Df;
      end loop;
      return R;
   end Chain;

   function "+" (A, B : Dual) return Dual is
      R : Dual := (V => A.V + B.V, D => Zeros);
   begin
      for I in R.D'Range loop
         R.D (I) := A.D (I) + B.D (I);
      end loop;
      return R;
   end "+";

   function "-" (A, B : Dual) return Dual is
      R : Dual := (V => A.V - B.V, D => Zeros);
   begin
      for I in R.D'Range loop
         R.D (I) := A.D (I) - B.D (I);
      end loop;
      return R;
   end "-";

   function "*" (A, B : Dual) return Dual is
      R : Dual := (V => A.V * B.V, D => Zeros);
   begin
      for I in R.D'Range loop
         R.D (I) := A.D (I) * B.V + A.V * B.D (I);
      end loop;
      return R;
   end "*";

   function "/" (A, B : Dual) return Dual is
      R : Dual := (V => A.V / B.V, D => Zeros);
   begin
      for I in R.D'Range loop
         R.D (I) := (A.D (I) * B.V - A.V * B.D (I)) / (B.V * B.V);
      end loop;
      return R;
   end "/";

   function "+" (A : Dual; B : Real) return Dual
   is (A + K (B));
   function "-" (A : Dual; B : Real) return Dual
   is (A - K (B));
   function "*" (A : Dual; B : Real) return Dual
   is (A * K (B));
   function "/" (A : Dual; B : Real) return Dual
   is (A / K (B));
   function "+" (A : Real; B : Dual) return Dual
   is (K (A) + B);
   function "-" (A : Real; B : Dual) return Dual
   is (K (A) - B);
   function "*" (A : Real; B : Dual) return Dual
   is (K (A) * B);
   function "/" (A : Real; B : Dual) return Dual
   is (K (A) / B);

   function Sqrt (A : Dual) return Dual is
      S : constant Real := N.Sqrt (A.V);
   begin
      return Chain (A, S, 0.5 / S);
   end Sqrt;

   function Sin (A : Dual) return Dual
   is (Chain (A, N.Sin (A.V), N.Cos (A.V)));
   function Cos (A : Dual) return Dual
   is (Chain (A, N.Cos (A.V), -N.Sin (A.V)));
   function Exp (A : Dual) return Dual is
      E : constant Real := N.Exp (A.V);
   begin
      return Chain (A, E, E);
   end Exp;
   function Ln (A : Dual) return Dual
   is (Chain (A, N.Ln (A.V), 1.0 / A.V));
   --  A**E for a variable exponent.
   function Pow (A, E : Dual) return Dual
   is (Exp (E * Ln (A)));

   function Finite (A : Dual) return Boolean is
   begin
      if not Is_Finite (A.V) then
         return False;
      end if;
      for I in A.D'Range loop
         if not Is_Finite (A.D (I)) then
            return False;
         end if;
      end loop;
      return True;
   end Finite;

   function Above (Name : String; Lo : Real) return Limit is
      R : Limit;
   begin
      R.Name (1 .. Name'Length) := Name;
      R.Length := Name'Length;
      R.Has_Lo := True;
      R.Lo := Lo;
      return R;
   end Above;

   function Between (Name : String; Lo, Hi : Real) return Limit is
      R : Limit := Above (Name, Lo);
   begin
      R.Has_Hi := True;
      R.Hi := Hi;
      return R;
   end Between;

   function Image (Item : Note) return String is
   begin
      case Item.Kind is
         when No_Note    =>
            return "";

         when Near_Limit =>
            return "near_limit: " & Item.Input (1 .. Item.Length);
      end case;
   end Image;

   function Is_Available (Item : Output) return Boolean
   is (Item.Available);
   function Reason (Item : Output) return String
   is (Item.Why (1 .. Item.Why_Len));

   procedure Require (Item : Output) is
   begin
      if not Item.Available then
         raise Unavailable with Item.Why (1 .. Item.Why_Len);
      end if;
   end Require;

   function Value (Item : Output) return Real is
   begin
      Require (Item);
      return Item.Nominal;
   end Value;
   function Std_Dev (Item : Output) return Real is
   begin
      Require (Item);
      return Item.Deviation;
   end Std_Dev;
   function Note_Of (Item : Output) return Note is
   begin
      Require (Item);
      return Item.Mark;
   end Note_Of;

   function Lift (P : Plain_Basis.N.Result) return N.Result
   is (if P.Success
       then Checked (P.Value)
       else (False, P.Fault_Kind, P.Name_Length, P.Reason_Length, P.Fault));
   function Lift (P : Plain_Bend.N.Result) return N.Result
   is (if P.Success
       then Checked (P.Value)
       else (False, P.Fault_Kind, P.Name_Length, P.Reason_Length, P.Fault));
   function Lift (P : Plain_Contraction.N.Result) return N.Result
   is (if P.Success
       then Checked (P.Value)
       else (False, P.Fault_Kind, P.Name_Length, P.Reason_Length, P.Fault));

   function Lift (P : Plain_Diffuser.N.Result) return N.Result
   is (if P.Success
       then Checked (P.Value)
       else (False, P.Fault_Kind, P.Name_Length, P.Reason_Length, P.Fault));

   function Lift (P : Plain_Entrance.N.Result) return N.Result
   is (if P.Success
       then Checked (P.Value)
       else (False, P.Fault_Kind, P.Name_Length, P.Reason_Length, P.Fault));
   function Lift (P : Plain_Expansion.N.Result) return N.Result
   is (if P.Success
       then Checked (P.Value)
       else (False, P.Fault_Kind, P.Name_Length, P.Reason_Length, P.Fault));

   function Lift (P : Plain_Valve.N.Result) return N.Result
   is (if P.Success
       then Checked (P.Value)
       else (False, P.Fault_Kind, P.Name_Length, P.Reason_Length, P.Fault));

   function Lift (P : Plain_Flow.N.Result) return N.Result
   is (if P.Success
       then Checked (P.Value)
       else (False, P.Fault_Kind, P.Name_Length, P.Reason_Length, P.Fault));

   function Lift (P : Plain_Nozzle.N.Result) return N.Result
   is (if P.Success
       then Checked (P.Value)
       else (False, P.Fault_Kind, P.Name_Length, P.Reason_Length, P.Fault));

   function Lift (P : Plain_Orifice.N.Result) return N.Result
   is (if P.Success
       then Checked (P.Value)
       else (False, P.Fault_Kind, P.Name_Length, P.Reason_Length, P.Fault));

   function Failed (F : Error) return Call_Result
   is (False, F.Kind, F.Name_Length, F.Reason_Length, F);

   function Pre_Check
     (Std : Vector; Lim : Limits; Count : Positive; R : Correlation)
      return Call_Result is
   begin
      for I in 1 .. Count loop
         if not Is_Finite (Std (I)) or else Std (I) < Zero then
            return
              Failed
                (Invalid
                   ("std_dev",
                    "of input "
                    & Lim (I).Name (1 .. Lim (I).Length)
                    & " must be finite and at least 0")
                   .Fault);
         end if;
      end loop;
      for I in 1 .. Count loop
         for J in 1 .. Count loop
            if not Is_Finite (R (I, J))
              or else abs R (I, J) > One
              or else R (I, J) /= R (J, I)
              or else (I = J and then R (I, J) /= One)
            then
               return
                 Failed
                   (Invalid
                      ("correlation",
                       "must be symmetric with unit diagonal in -1 to 1")
                      .Fault);
            end if;
         end loop;
      end loop;
      return (True, No_Value, 0, 0, (others => <>), Count, Zeros);
   end Pre_Check;

   --  Variance = sum g(i) g(j) u(i) u(j) r(i,j).
   function Deviation_Of
     (G, U : Vector; Count : Positive; R : Correlation) return Real
   is
      Var   : Real := Zero;
      Scale : Real := Zero;
   begin
      for I in 1 .. Count loop
         for J in 1 .. Count loop
            if U (I) /= Zero and then U (J) /= Zero and then R (I, J) /= Zero
            then
               Var := Var + G (I) * G (J) * U (I) * U (J) * R (I, J);
            end if;
         end loop;
      end loop;
      if Is_Finite (Var) then
         return (if Var > Zero then Sqrt (Var) else Zero);
      end if;
      for I in 1 .. Count loop
         Scale := Real'Max (Scale, abs (G (I) * U (I)));
      end loop;
      if not Is_Finite (Scale) or else Scale = Zero then
         return N.Sqrt (-One);
      end if;
      Var := Zero;
      for I in 1 .. Count loop
         for J in 1 .. Count loop
            if U (I) /= Zero and then U (J) /= Zero and then R (I, J) /= Zero
            then
               Var :=
                 Var
                 + (G (I) * U (I) / Scale)
                   * (G (J) * U (J) / Scale)
                   * R (I, J);
            end if;
         end loop;
      end loop;
      if not Is_Finite (Var) then
         return N.Sqrt (-One);
      end if;
      return Scale * (if Var > Zero then Sqrt (Var) else Zero);
   end Deviation_Of;

   Slope_Reason : constant String := "the slope is not finite";

   --  Checks in the order: deviations, correlation, plain call, slope.
   function Run
     (Plain : N.Result;
      X, U  : Vector;
      Count : Positive;
      Lim   : Limits;
      R     : Correlation;
      F     : Dual;
      Extra : Note := (others => <>)) return Call_Result
   is
      Pre  : constant Call_Result := Pre_Check (U, Lim, Count, R);
      Mark : Note;
      Dev  : Real;
   begin
      if not Pre.Success then
         return Pre;
      elsif not Plain.Success then
         return Failed (Plain.Fault);
      elsif not Finite (F) then
         declare
            Gone : Output;
         begin
            Gone.Why (1 .. Slope_Reason'Length) := Slope_Reason;
            Gone.Why_Len := Slope_Reason'Length;
            return (True, No_Value, 0, 0, Gone, Count, Zeros);
         end;
      end if;
      Dev := Deviation_Of (F.D, U, Count, R);
      if not Is_Finite (Dev) then
         declare
            Gone : Output;
         begin
            Gone.Why (1 .. Slope_Reason'Length) := Slope_Reason;
            Gone.Why_Len := Slope_Reason'Length;
            return (True, No_Value, 0, 0, Gone, Count, Zeros);
         end;
      end if;
      for I in 1 .. Count loop
         if Mark.Kind = No_Note and then U (I) > Zero then
            if (Lim (I).Has_Lo and then X (I) - Two * U (I) < Lim (I).Lo)
              or else (Lim (I).Has_Hi
                       and then X (I) + Two * U (I) > Lim (I).Hi)
            then
               Mark := (Near_Limit, Lim (I).Length, Lim (I).Name);
            end if;
         end if;
      end loop;
      if Mark.Kind = No_Note then
         Mark := Extra;
      end if;
      return
        (True,
         No_Value,
         0,
         0,
         (Available => True,
          Nominal   => Plain.Value,
          Deviation => Dev,
          Mark      => Mark,
          Why       => [others => ' '],
          Why_Len   => 0),
         Count,
         F.D);
   end Run;

   Seam_Reason : constant String := "the formula changes within 2 deviations";

   function Run_Seam
     (Plain     : N.Result;
      X, U      : Vector;
      Count     : Positive;
      Lim       : Limits;
      R         : Correlation;
      Q         : Dual;
      C         : Real;
      Low, High : Dual;
      Step      : Real;
      Seam_Name : String) return Call_Result
   is
      Pre     : constant Call_Result := Pre_Check (U, Lim, Count, R);
      Sd      : constant Real := Deviation_Of (Q.D, U, Count, R);
      Nominal : constant Dual := (if Q.V > C then High else Low);
      Gone    : Output;
   begin
      if not Pre.Success then
         return Pre;
      elsif not Plain.Success then
         return Failed (Plain.Fault);
      elsif Sd > Zero and then abs (Q.V - C) <= Two * Sd then
         if Finite (Low)
           and then Finite (High)
           and then (Low.V /= High.V or else Low.D /= High.D)
         then
            declare
               Dev_Low  : constant Real := Deviation_Of (Low.D, U, Count, R);
               Dev_High : constant Real := Deviation_Of (High.D, U, Count, R);
               Best     : constant Dual :=
                 (if Dev_High > Dev_Low then High else Low);
               Uu       : constant Real := Real'Max (Dev_Low, Dev_High);
            begin
               if Is_Finite (Step)
                 and then (Step <= 0.01 * Uu or else (Step = Zero))
               then
                  declare
                     Scaled : Dual := Best;
                     Factor : constant Real :=
                       (if Uu > Zero then (Uu + Step) / Uu else One);
                     Mark   : Note :=
                       (Near_Limit, Seam_Name'Length, [others => ' ']);
                  begin
                     Mark.Input (1 .. Seam_Name'Length) := Seam_Name;
                     for I in Scaled.D'Range loop
                        Scaled.D (I) := Scaled.D (I) * Factor;
                     end loop;
                     return Run (Plain, X, U, Count, Lim, R, Scaled, Mark);
                  end;
               end if;
            end;
         elsif Finite (Low) and then Finite (High) then
            return Run (Plain, X, U, Count, Lim, R, Nominal);
         end if;
         Gone.Why (1 .. Seam_Reason'Length) := Seam_Reason;
         Gone.Why_Len := Seam_Reason'Length;
         return (True, No_Value, 0, 0, Gone, Count, Zeros);
      end if;
      return Run (Plain, X, U, Count, Lim, R, Nominal);
   end Run_Seam;

   function Change_K_Basis
     (K1, D1, D2 : Measured; R : Correlation := Identity) return Call_Result
   is
      X : constant Vector := [K1.Value, D1.Value, D2.Value, others => 0.0];
      U : constant Vector :=
        [K1.Std_Dev, D1.Std_Dev, D2.Std_Dev, others => 0.0];
      V : constant Duals := Vars (X);
      Q : constant Dual := V (3) / V (2);
      L : constant Limits :=
        [Above ("k1", 0.0),
         Above ("d1", 0.0),
         Above ("d2", 0.0),
         others => <>];
   begin
      return
        Run
          (Lift (Plain_Basis.Change_K_Basis (K1.Value, D1.Value, D2.Value)),
           X,
           U,
           3,
           L,
           R,
           V (1) * (Q * Q * Q * Q));
   end Change_K_Basis;

   function Pressure_Drop
     (K, Rho, V : Measured; R : Correlation := Identity) return Call_Result
   is
      X : constant Vector := [K.Value, Rho.Value, V.Value, others => 0.0];
      U : constant Vector :=
        [K.Std_Dev, Rho.Std_Dev, V.Std_Dev, others => 0.0];
      D : constant Duals := Vars (X);
      L : constant Limits :=
        [Above ("k", 0.0),
         Above ("rho", 0.0),
         (Name => "v       ", Length => 1, others => <>),
         others => <>];
   begin
      return
        Run
          (Lift (Plain_Basis.Pressure_Drop (K.Value, Rho.Value, V.Value)),
           X,
           U,
           3,
           L,
           R,
           D (1) * D (2) * (D (3) * D (3)) * 0.5);
   end Pressure_Drop;

   function K_From_Pressure_Drop
     (Dp, Rho, V : Measured; R : Correlation := Identity) return Call_Result
   is
      X : constant Vector := [Dp.Value, Rho.Value, V.Value, others => 0.0];
      U : constant Vector :=
        [Dp.Std_Dev, Rho.Std_Dev, V.Std_Dev, others => 0.0];
      D : constant Duals := Vars (X);
      L : constant Limits :=
        [Above ("dp", 0.0),
         Above ("rho", 0.0),
         (Name => "v       ", Length => 1, others => <>),
         others => <>];
   begin
      return
        Run
          (Lift
             (Plain_Basis.K_From_Pressure_Drop (Dp.Value, Rho.Value, V.Value)),
           X,
           U,
           3,
           L,
           R,
           D (1) * 2.0 / (D (2) * (D (3) * D (3))));
   end K_From_Pressure_Drop;

   function Bend_Rounded
     (D, Rc, Angle, Fd : Measured; R : Correlation := Identity)
      return Call_Result
   is
      X  : constant Vector :=
        [D.Value, Rc.Value, Angle.Value, Fd.Value, others => 0.0];
      U  : constant Vector :=
        [D.Std_Dev, Rc.Std_Dev, Angle.Std_Dev, Fd.Std_Dev, others => 0.0];
      W  : constant Duals := Vars (X);
      Rr : constant Dual := W (2) / W (1);
      A  : constant Dual := W (3) * (Pi / 180.0);
      S  : constant Dual := Sin (A * 0.5);
      P  : constant Dual := W (3) / 45.0;
      F  : constant Dual :=
        W (4)
        * A
        * Rr
        + (0.10 + 2.4 * W (4)) * S
        + 6.6 * W (4) * (Sqrt (S) + S) / Pow (Rr, P);
      L  : constant Limits :=
        [Above ("d", 0.0),
         Above ("rc", 0.0),
         Between ("angle", 0.0, 180.0),
         Above ("fd", 0.0),
         others => <>];
   begin
      return
        Run
          (Lift
             (Plain_Bend.Bend_Rounded
                (D.Value, Rc.Value, Angle.Value, Fd.Value)),
           X,
           U,
           4,
           L,
           R,
           F);
   end Bend_Rounded;

   function Bend_Miter
     (Angle : Measured; R : Correlation := Identity) return Call_Result
   is
      X : constant Vector := [Angle.Value, others => 0.0];
      U : constant Vector := [Angle.Std_Dev, others => 0.0];
      W : constant Duals := Vars (X);
      S : constant Dual := Sin (W (1) * (Pi / 360.0));
      L : constant Limits := [Between ("angle", 0.0, 180.0), others => <>];
   begin
      return
        Run
          (Lift (Plain_Bend.Bend_Miter (Angle.Value)),
           X,
           U,
           1,
           L,
           R,
           0.42 * S + 2.56 * (S * S * S));
   end Bend_Miter;

   function Expansion_Sudden
     (D1, D2 : Measured; R : Correlation := Identity) return Call_Result
   is
      X  : constant Vector := [D1.Value, D2.Value, others => 0.0];
      U  : constant Vector := [D1.Std_Dev, D2.Std_Dev, others => 0.0];
      W  : constant Duals := Vars (X);
      Q  : constant Dual := W (1) / W (2);
      Om : constant Dual := 1.0 - Q * Q;
      L  : constant Limits :=
        [Between ("d1", 0.0, D2.Value), Above ("d2", 0.0), others => <>];
   begin
      return
        Run
          (Lift (Plain_Expansion.Expansion_Sudden (D1.Value, D2.Value)),
           X,
           U,
           2,
           L,
           R,
           Om * Om);
   end Expansion_Sudden;

   function Cv_To_Kv
     (Cv : Measured; R : Correlation := Identity) return Call_Result
   is
      X : constant Vector := [Cv.Value, others => 0.0];
      U : constant Vector := [Cv.Std_Dev, others => 0.0];
      L : constant Limits := [Above ("cv", 0.0), others => <>];
   begin
      --  Withdrawn: the plain call gives the error for every input.
      return
        Run
          (Lift (Plain_Valve.Cv_To_Kv (Cv.Value)),
           X,
           U,
           1,
           L,
           R,
           Grad (0.0, Zeros));
   end Cv_To_Kv;

   function Kv_To_Cv
     (Kv : Measured; R : Correlation := Identity) return Call_Result
   is
      X : constant Vector := [Kv.Value, others => 0.0];
      U : constant Vector := [Kv.Std_Dev, others => 0.0];
      L : constant Limits := [Above ("kv", 0.0), others => <>];
   begin
      --  Withdrawn: the plain call gives the error for every input.
      return
        Run
          (Lift (Plain_Valve.Kv_To_Cv (Kv.Value)),
           X,
           U,
           1,
           L,
           R,
           Grad (0.0, Zeros));
   end Kv_To_Cv;

   function K_To_Kv
     (K, D : Measured; R : Correlation := Identity) return Call_Result
   is
      X : constant Vector := [K.Value, D.Value, others => 0.0];
      U : constant Vector := [K.Std_Dev, D.Std_Dev, others => 0.0];
      L : constant Limits :=
        [Above ("k", 0.0), Above ("d", 0.0), others => <>];
   begin
      --  Withdrawn: the plain call gives the error for every input.
      return
        Run
          (Lift (Plain_Valve.K_To_Kv (K.Value, D.Value)),
           X,
           U,
           2,
           L,
           R,
           Grad (0.0, Zeros));
   end K_To_Kv;

   function Kv_To_K
     (Kv, D : Measured; R : Correlation := Identity) return Call_Result
   is
      X : constant Vector := [Kv.Value, D.Value, others => 0.0];
      U : constant Vector := [Kv.Std_Dev, D.Std_Dev, others => 0.0];
      L : constant Limits :=
        [Above ("kv", 0.0), Above ("d", 0.0), others => <>];
   begin
      --  Withdrawn: the plain call gives the error for every input.
      return
        Run
          (Lift (Plain_Valve.Kv_To_K (Kv.Value, D.Value)),
           X,
           U,
           2,
           L,
           R,
           Grad (0.0, Zeros));
   end Kv_To_K;

   function K_To_Cv
     (K, D : Measured; R : Correlation := Identity) return Call_Result
   is
      X   : constant Vector := [K.Value, D.Value, others => 0.0];
      U   : constant Vector := [K.Std_Dev, D.Std_Dev, others => 0.0];
      --  Cv = c d^2 / sqrt(k): c is the plain value at k = d = 1.
      One : constant N.Result := Lift (Plain_Valve.K_To_Cv (1.0, 1.0));
      L   : constant Limits :=
        [Above ("k", 0.0), Above ("d", 0.0), others => <>];
      W   : constant Duals := Vars (X);
   begin
      return
        Run
          (Lift (Plain_Valve.K_To_Cv (K.Value, D.Value)),
           X,
           U,
           2,
           L,
           R,
           One.Value * (W (2) * W (2)) / Sqrt (W (1)));
   end K_To_Cv;

   function Cv_To_K
     (Cv, D : Measured; R : Correlation := Identity) return Call_Result
   is
      X   : constant Vector := [Cv.Value, D.Value, others => 0.0];
      U   : constant Vector := [Cv.Std_Dev, D.Std_Dev, others => 0.0];
      --  K = c d^4 / cv^2: c is the plain value at cv = d = 1.
      One : constant N.Result := Lift (Plain_Valve.Cv_To_K (1.0, 1.0));
      L   : constant Limits :=
        [Above ("cv", 0.0), Above ("d", 0.0), others => <>];
      W   : constant Duals := Vars (X);
      Q   : constant Dual := (W (2) * W (2)) / W (1);
   begin
      return
        Run
          (Lift (Plain_Valve.Cv_To_K (Cv.Value, D.Value)),
           X,
           U,
           2,
           L,
           R,
           One.Value * (Q * Q));
   end Cv_To_K;

   --  Rounded entrance with r = rc / d: the formula for r <= 1.
   function Rounded_Formula (W : Duals) return Dual;
   function Rounded_Formula (W : Duals) return Dual is
      Rr  : constant Dual := W (2) / W (1);
      Om  : constant Dual := 1.0 - Rr;
      S   : constant Dual := Om * 0.30 / (Sqrt (Rr) + 1.0) + Om * 0.70;
      S2  : constant Dual := S * S;
      L1  : constant Dual := S2 * S2 * 0.622;
      Lam : constant Dual := L1 + 1.0;
   begin
      return (1.0 - Rr * 0.569) * Lam * Lam * 0.0696 + L1 * L1;
   end Rounded_Formula;

   function Entrance_Rounded
     (D, Rc : Measured; R : Correlation := Identity) return Call_Result
   is
      X : constant Vector := [D.Value, Rc.Value, others => 0.0];
      U : constant Vector := [D.Std_Dev, Rc.Std_Dev, others => 0.0];
      W : constant Duals := Vars (X);
      P : constant Duals := Vars ([D.Value, D.Value, others => 0.0]);
      L : constant Limits :=
        [Above ("d", 0.0), Above ("rc", 0.0), others => <>];
   begin
      return
        Run_Seam
          (Lift (Plain_Entrance.Entrance_Rounded (D.Value, Rc.Value)),
           X,
           U,
           2,
           L,
           R,
           W (2) / W (1),
           1.0,
           Rounded_Formula (W),
           K (0.03),
           abs (Rounded_Formula (P).V - 0.03),
           "rc");
   end Entrance_Rounded;

   function Entrance_Angled
     (Angle : Measured; R : Correlation := Identity) return Call_Result
   is
      X : constant Vector := [Angle.Value, others => 0.0];
      U : constant Vector := [Angle.Std_Dev, others => 0.0];
      W : constant Duals := Vars (X);
      C : constant Dual := Cos (W (1) * (Pi / 180.0));
      L : constant Limits := [Between ("angle", 0.0, 90.0), others => <>];
   begin
      return
        Run
          (Lift (Plain_Entrance.Entrance_Angled (Angle.Value)),
           X,
           U,
           1,
           L,
           R,
           C * (C * 0.20 + 0.30) + 0.57);
   end Entrance_Angled;

   function Entrance_Beveled
     (D, L, Angle : Measured; R : Correlation := Identity) return Call_Result
   is
      X    : constant Vector := [D.Value, L.Value, Angle.Value, others => 0.0];
      U    : constant Vector :=
        [D.Std_Dev, L.Std_Dev, Angle.Std_Dev, others => 0.0];
      W    : constant Duals := Vars (X);
      Xr   : constant Dual := W (2) / W (1);
      A    : constant Dual := W (3) / 90.0;
      Cb   : constant Dual := (1.0 - A) * Pow (A, K (1.0) / (Xr + 1.0));
      Expo : constant Dual := (1.0 - Pow (Xr, K (0.25))) / 2.0;
      L1   : constant Dual := (1.0 - Cb * Pow (Xr, Expo) * 1.5) * 0.622;
      Lam  : constant Dual := L1 + 1.0;
      Lm   : constant Limits :=
        [Above ("d", 0.0),
         Above ("l", 0.0),
         Between ("angle", 0.0, 90.0),
         others => <>];
   begin
      return
        Run
          (Lift
             (Plain_Entrance.Entrance_Beveled (D.Value, L.Value, Angle.Value)),
           X,
           U,
           3,
           Lm,
           R,
           (1.0 - Cb * Xr) * Lam * Lam * 0.0696 + L1 * L1);
   end Entrance_Beveled;

   function Entrance_Beveled_Orifice
     (D, D_O, L, Angle : Measured; R : Correlation := Identity)
      return Call_Result
   is
      X    : constant Vector :=
        [D.Value, D_O.Value, L.Value, Angle.Value, others => 0.0];
      U    : constant Vector :=
        [D.Std_Dev, D_O.Std_Dev, L.Std_Dev, Angle.Std_Dev, others => 0.0];
      W    : constant Duals := Vars (X);
      B    : constant Dual := W (2) / W (1);
      T    : constant Dual := W (3) / W (2);
      G    : constant Dual := W (4) / 90.0;
      Cb   : constant Dual := (1.0 - G) * Pow (G, K (1.0) / (T + 1.0));
      Expo : constant Dual := (1.0 - Pow (T, K (0.25))) / 2.0;
      Lam  : constant Dual := (1.0 - Cb * Pow (T, Expo)) * 0.622 + 1.0;
      Diff : constant Dual := Lam - B * B;
      Lm   : constant Limits :=
        [Above ("d", D_O.Value),
         Between ("d_o", 0.0, D.Value),
         Above ("l", 0.0),
         Between ("angle", 0.0, 90.0),
         others => <>];
   begin
      return
        Run
          (Lift
             (Plain_Entrance.Entrance_Beveled_Orifice
                (D.Value, D_O.Value, L.Value, Angle.Value)),
           X,
           U,
           4,
           Lm,
           R,
           (1.0 - Cb * T) * Lam * Lam * 0.0696 + Diff * Diff);
   end Entrance_Beveled_Orifice;

   --  Distance entrance with r = t / d: the polynomial for r <= 0.05.
   function Distance_Formula (W : Duals) return Dual;
   function Distance_Formula (W : Duals) return Dual is
      Rr : constant Dual := W (2) / W (1);
   begin
      return K (1.12) + Rr * (K (-22.0) + Rr * (K (216.0) + Rr * 80.0));
   end Distance_Formula;

   function Entrance_Distance
     (D, T : Measured; R : Correlation := Identity) return Call_Result
   is
      X : constant Vector := [D.Value, T.Value, others => 0.0];
      U : constant Vector := [D.Std_Dev, T.Std_Dev, others => 0.0];
      W : constant Duals := Vars (X);
      P : constant Duals := Vars ([D.Value, D.Value * 0.05, others => 0.0]);
      L : constant Limits :=
        [Above ("d", 0.0), Above ("t", 0.0), others => <>];
   begin
      return
        Run_Seam
          (Lift (Plain_Entrance.Entrance_Distance (D.Value, T.Value)),
           X,
           U,
           2,
           L,
           R,
           W (2) / W (1),
           0.05,
           Distance_Formula (W),
           K (0.57),
           abs (Distance_Formula (P).V - 0.57),
           "t");
   end Entrance_Distance;

   --  The shared part of the contraction formulas, with b = d2 / d1:
   --  M = 0.215 (1 - b^2) + 0.785 (1 - b^5) and Om5 = 1 - b^5.
   procedure Poly_M (B : Dual; M, Om5 : out Dual);
   procedure Poly_M (B : Dual; M, Om5 : out Dual) is
      B2 : constant Dual := B * B;
   begin
      Om5 := 1.0 - B2 * B2 * B;
      M := (1.0 - B2) * 0.215 + Om5 * 0.785;
   end Poly_M;

   function Contraction_Sudden
     (D1, D2 : Measured; R : Correlation := Identity) return Call_Result
   is
      X   : constant Vector := [D1.Value, D2.Value, others => 0.0];
      U   : constant Vector := [D1.Std_Dev, D2.Std_Dev, others => 0.0];
      W   : constant Duals := Vars (X);
      M   : Dual;
      Om5 : Dual;
      L   : constant Limits :=
        [Between ("d1", D2.Value, Real'Safe_Last),
         Between ("d2", 0.0, D1.Value),
         others => <>];
   begin
      Poly_M (W (2) / W (1), M, Om5);
      declare
         L1  : constant Dual := M * 0.622;
         Lam : constant Dual := L1 + 1.0;
      begin
         return
           Run
             (Lift (Plain_Contraction.Contraction_Sudden (D1.Value, D2.Value)),
              X,
              U,
              2,
              L,
              R,
              Om5 * Lam * Lam * 0.0696 + L1 * L1);
      end;
   end Contraction_Sudden;

   function Contraction_Rounded
     (D1, D2, Rc : Measured; R : Correlation := Identity) return Call_Result
   is
      X   : constant Vector := [D1.Value, D2.Value, Rc.Value, others => 0.0];
      U   : constant Vector :=
        [D1.Std_Dev, D2.Std_Dev, Rc.Std_Dev, others => 0.0];
      W   : constant Duals := Vars (X);
      B   : constant Dual := W (2) / W (1);
      M   : Dual;
      Om5 : Dual;
      L   : constant Limits :=
        [Between ("d1", D2.Value, Real'Safe_Last),
         Between ("d2", 0.0, D1.Value),
         Between ("rc", 0.0, D2.Value),
         others => <>];
   begin
      Poly_M (B, M, Om5);
      declare
         Rr  : constant Dual := W (3) / W (2);
         Q   : constant Dual := (1.0 - Rr) / (Sqrt (Rr) + 1.0);
         S   : constant Dual := Q * 0.30 + (1.0 - Rr) * 0.70;
         S2  : constant Dual := S * S;
         L1  : constant Dual := S2 * S2 * M * 0.622;
         Wk  : constant Dual := (1.0 - B) + B * Q;
         Lam : constant Dual := L1 + 1.0;
      begin
         return
           Run
             (Lift
                (Plain_Contraction.Contraction_Rounded
                   (D1.Value, D2.Value, Rc.Value)),
              X,
              U,
              3,
              L,
              R,
              Wk * (1.0 - Rr * 0.569) * Om5 * Lam * Lam * 0.0696 + L1 * L1);
      end;
   end Contraction_Rounded;

   function Contraction_Conical
     (D1, D2, Angle, Fd : Measured; R : Correlation := Identity)
      return Call_Result
   is
      X   : constant Vector :=
        [D1.Value, D2.Value, Angle.Value, Fd.Value, others => 0.0];
      U   : constant Vector :=
        [D1.Std_Dev, D2.Std_Dev, Angle.Std_Dev, Fd.Std_Dev, others => 0.0];
      W   : constant Duals := Vars (X);
      B   : constant Dual := W (2) / W (1);
      M   : Dual;
      Om5 : Dual;
      L   : constant Limits :=
        [Between ("d1", D2.Value, Real'Safe_Last),
         Between ("d2", 0.0, D1.Value),
         Between ("angle", 0.0, 180.0),
         Above ("fd", 0.0),
         others => <>];
   begin
      Poly_M (B, M, Om5);
      declare
         Sh  : constant Dual := Sin (W (3) * (Pi / 360.0));
         L1  : constant Dual := Pow (W (3) / 180.0, K (0.8)) * M * 0.622;
         Lam : constant Dual := L1 + 1.0;
         B2  : constant Dual := B * B;
      begin
         return
           Run
             (Lift
                (Plain_Contraction.Contraction_Conical
                   (D1.Value, D2.Value, Angle.Value, Fd.Value)),
              X,
              U,
              4,
              L,
              R,
              Sh
              * Om5
              * Lam
              * Lam
              * 0.0696
              + L1 * L1
              + W (4) * (1.0 - B2 * B2) / (Sh * 8.0));
      end;
   end Contraction_Conical;

   --  Beveled contraction: the formula for d2 < d1, with b = d2 / d1.
   function Beveled_Formula (W : Duals) return Dual;
   function Beveled_Formula (W : Duals) return Dual is
      B     : constant Dual := W (2) / W (1);
      M     : Dual;
      Om5   : Dual;
      Half  : constant Dual := W (4) * (Pi / 360.0);
      Tan_H : constant Dual := Sin (Half) / Cos (Half);
      Cb    : constant Dual := (W (3) / W (2)) * 2.0 * B * Tan_H / (1.0 - B);
      Power : constant Dual := Pow (W (4) / 180.0, K (0.8));
   begin
      Poly_M (B, M, Om5);
      declare
         L1   : constant Dual := (1.0 + Cb * (Power - 1.0)) * M * 0.622;
         Lead : constant Dual := (1.0 + Cb * (Sin (Half) - 1.0)) * 0.0696;
         Lam  : constant Dual := L1 + 1.0;
      begin
         return Lead * Om5 * Lam * Lam + L1 * L1;
      end;
   end Beveled_Formula;

   function Contraction_Beveled
     (D1, D2, L, Angle : Measured; R : Correlation := Identity)
      return Call_Result
   is
      X  : constant Vector :=
        [D1.Value, D2.Value, L.Value, Angle.Value, others => 0.0];
      U  : constant Vector :=
        [D1.Std_Dev, D2.Std_Dev, L.Std_Dev, Angle.Std_Dev, others => 0.0];
      W  : constant Duals := Vars (X);
      P  : constant Duals :=
        Vars
          ([D1.Value,
            D1.Value * (1.0 - 1.0E-6),
            L.Value,
            Angle.Value,
            others => 0.0]);
      Lm : constant Limits :=
        [Between ("d1", D2.Value, Real'Safe_Last),
         Between ("d2", 0.0, D1.Value),
         Above ("l", 0.0),
         Between ("angle", 0.0, 180.0),
         others => <>];
   begin
      --  Q is minus d2 / d1: above -1 when d2 < d1, else the value is zero.
      return
        Run_Seam
          (Lift
             (Plain_Contraction.Contraction_Beveled
                (D1.Value, D2.Value, L.Value, Angle.Value)),
           X,
           U,
           4,
           Lm,
           R,
           0.0 - W (2) / W (1),
           -1.0,
           K (0.0),
           Beveled_Formula (W),
           abs (Beveled_Formula (P).V),
           "d2");
   end Contraction_Beveled;

   --  Conical diffuser: bit 0 of the mask is angle > 20, bit 1 is angle > 60
   --  and bit 2 is d1 / d2 > 0.5.
   type Seam_Mask is mod 8;
   function Conical_Formula (X : Vector; Mask : Seam_Mask) return Dual;
   function Conical_Formula (X : Vector; Mask : Seam_Mask) return Dual is
      W    : constant Duals := Vars (X);
      B    : constant Dual := W (1) / W (2);
      B2   : constant Dual := B * B;
      B4   : constant Dual := B2 * B2;
      Om2  : constant Dual := 1.0 - B2;
      E    : constant Dual := Om2 * Om2;
      H    : constant Dual := W (3) * (Pi / 360.0);
      Fr   : constant Dual := W (4) * (1.0 - B4) / (Sin (H) * 8.0);
      High : constant Boolean := (Mask and 4) /= 0;
   begin
      if (Mask and 2) /= 0 then
         declare
            Root : constant Dual := Sqrt ((W (3) - 60.0) / 120.0);
            G    : constant Dual :=
              (if High
               then 1.205 - Root * 0.20
               else 1.205 - (0.0625 - B4) * 3.28 - B4 * B * B * Root * 12.8);
         begin
            return G * E;
         end;
      elsif (Mask and 1) /= 0 then
         declare
            G0 : constant Dual :=
              Sqrt (Sin ((W (3) - 15.0) * (Pi / 90.0))) * 1.366 - 0.170;
            G  : constant Dual :=
              (if High
               then G0
               else G0 - (0.0625 - B4) * Sqrt ((W (3) - 20.0) / 40.0) * 3.28);
         begin
            return G * E + Fr;
         end;
      end if;
      return Pow (Sin (H) / Cos (H), K (1.75)) * E * 8.30 + Fr;
   end Conical_Formula;

   type Seam_Reals is array (1 .. 3) of Real;
   type Seam_Points is array (1 .. 3) of Vector;

   function Seam_Gone return Call_Result;

   function Seam_Gone return Call_Result is
      Gone : Output;
   begin
      Gone.Why (1 .. Seam_Reason'Length) := Seam_Reason;
      Gone.Why_Len := Seam_Reason'Length;
      return (True, No_Value, 0, 0, Gone, 4, Zeros);
   end Seam_Gone;

   procedure Scan_Seams
     (Qs    : Duals;
      Cs    : Seam_Reals;
      U     : Vector;
      R     : Correlation;
      Mask0 : out Seam_Mask;
      Near  : out Seam_Mask;
      First : out Natural);

   procedure Scan_Seams
     (Qs    : Duals;
      Cs    : Seam_Reals;
      U     : Vector;
      R     : Correlation;
      Mask0 : out Seam_Mask;
      Near  : out Seam_Mask;
      First : out Natural) is
   begin
      Mask0 := 0;
      Near := 0;
      First := 0;
      for S in 1 .. 3 loop
         if Qs (S).V > Cs (S) then
            Mask0 := Mask0 or Seam_Mask (2**(S - 1));
         end if;
         declare
            Sd : constant Real := Deviation_Of (Qs (S).D, U, 4, R);
         begin
            if Sd > Zero and then abs (Qs (S).V - Cs (S)) <= Two * Sd then
               Near := Near or Seam_Mask (2**(S - 1));
               if First = 0 then
                  First := S;
               end if;
            end if;
         end;
      end loop;
   end Scan_Seams;

   procedure Worst_Case
     (X       : Vector;
      U       : Vector;
      Mask0   : Seam_Mask;
      Near    : Seam_Mask;
      R       : Correlation;
      Nominal : Dual;
      Best    : out Dual;
      Best_U  : out Real;
      Differs : out Boolean;
      Failed  : out Boolean);

   procedure Worst_Case
     (X       : Vector;
      U       : Vector;
      Mask0   : Seam_Mask;
      Near    : Seam_Mask;
      R       : Correlation;
      Nominal : Dual;
      Best    : out Dual;
      Best_U  : out Real;
      Differs : out Boolean;
      Failed  : out Boolean) is
   begin
      Best := Nominal;
      Best_U := -One;
      Differs := False;
      Failed := False;
      for Sub in Seam_Mask loop
         if (Sub and not Near) = 0 then
            declare
               Cand : constant Dual :=
                 Conical_Formula (X, (Mask0 and not Near) or Sub);
               Uc   : Real;
            begin
               if not Finite (Cand) then
                  Failed := True;
                  return;
               end if;
               Differs :=
                 Differs
                 or else Cand.V /= Nominal.V
                 or else Cand.D /= Nominal.D;
               Uc := Deviation_Of (Cand.D, U, 4, R);
               if Uc > Best_U then
                  Best_U := Uc;
                  Best := Cand;
               end if;
            end;
         end if;
      end loop;
   end Worst_Case;

   procedure Seam_Step
     (Proj   : Seam_Points;
      Mask0  : Seam_Mask;
      Near   : Seam_Mask;
      Step   : out Real;
      Failed : out Boolean);

   procedure Seam_Step
     (Proj   : Seam_Points;
      Mask0  : Seam_Mask;
      Near   : Seam_Mask;
      Step   : out Real;
      Failed : out Boolean) is
   begin
      Step := Zero;
      Failed := False;
      for S in 1 .. 3 loop
         if (Near and Seam_Mask (2**(S - 1))) /= 0 then
            declare
               Bit  : constant Seam_Mask := Seam_Mask (2**(S - 1));
               Base : constant Seam_Mask := Mask0 and not Bit;
               A    : constant Dual := Conical_Formula (Proj (S), Base);
               Bb   : constant Dual := Conical_Formula (Proj (S), Base or Bit);
            begin
               if not (Is_Finite (A.V) and then Is_Finite (Bb.V)) then
                  Failed := True;
                  return;
               end if;
               Step := Real'Max (Step, abs (A.V - Bb.V));
            end;
         end if;
      end loop;
   end Seam_Step;

   function Diffuser_Conical
     (D1, D2, Angle, Fd : Measured; R : Correlation := Identity)
      return Call_Result
   is
      X     : constant Vector :=
        [D1.Value, D2.Value, Angle.Value, Fd.Value, others => 0.0];
      U     : constant Vector :=
        [D1.Std_Dev, D2.Std_Dev, Angle.Std_Dev, Fd.Std_Dev, others => 0.0];
      W     : constant Duals := Vars (X);
      Lm    : constant Limits :=
        [Between ("d1", 0.0, D2.Value),
         Between ("d2", D1.Value, Real'Safe_Last),
         Between ("angle", 0.0, 180.0),
         Above ("fd", 0.0),
         others => <>];
      Plain : constant N.Result :=
        Lift
          (Plain_Diffuser.Diffuser_Conical
             (D1.Value, D2.Value, Angle.Value, Fd.Value));
      Pre   : constant Call_Result := Pre_Check (U, Lm, 4, R);
      Names : constant array (1 .. 3) of String (1 .. 5) :=
        ["angle", "angle", "d1   "];
      Lens  : constant array (1 .. 3) of Natural := [5, 5, 2];
      Cs    : constant Seam_Reals := [20.0, 60.0, 0.5];
      Qs    : constant Duals :=
        [1 => W (3), 2 => W (3), 3 => W (1) / W (2), others => K (0.0)];
      Proj  : constant Seam_Points :=
        [[D1.Value, D2.Value, 20.0, Fd.Value, others => 0.0],
         [D1.Value, D2.Value, 60.0, Fd.Value, others => 0.0],
         [D2.Value * 0.5, D2.Value, Angle.Value, Fd.Value, others => 0.0]];
      Mask0 : Seam_Mask;
      Near  : Seam_Mask;
      First : Natural;
   begin
      if not Pre.Success then
         return Pre;
      elsif not Plain.Success then
         return Failed (Plain.Fault);
      end if;
      Scan_Seams (Qs, Cs, U, R, Mask0, Near, First);
      declare
         Nominal : constant Dual := Conical_Formula (X, Mask0);
         Best    : Dual;
         Best_U  : Real;
         Differs : Boolean;
         Step    : Real;
         Failed  : Boolean;
      begin
         if Near = 0 then
            return Run (Plain, X, U, 4, Lm, R, Nominal);
         end if;
         Worst_Case
           (X, U, Mask0, Near, R, Nominal, Best, Best_U, Differs, Failed);
         if Failed then
            return Seam_Gone;
         elsif not Differs then
            return Run (Plain, X, U, 4, Lm, R, Nominal);
         end if;
         Seam_Step (Proj, Mask0, Near, Step, Failed);
         if Failed then
            return Seam_Gone;
         end if;
         if Step <= 0.01 * Best_U then
            declare
               Scaled : Dual := Best;
               Factor : constant Real :=
                 (if Best_U > Zero then (Best_U + Step) / Best_U else One);
               Mark   : Note := (Near_Limit, Lens (First), [others => ' ']);
            begin
               Mark.Input (1 .. Lens (First)) :=
                 Names (First) (1 .. Lens (First));
               for I in Scaled.D'Range loop
                  Scaled.D (I) := Scaled.D (I) * Factor;
               end loop;
               return Run (Plain, X, U, 4, Lm, R, Scaled, Mark);
            end;
         end if;
         return Seam_Gone;
      end;
   end Diffuser_Conical;

   function Diffuser_Curved
     (D1, D2, L : Measured; R : Correlation := Identity) return Call_Result
   is
      X   : constant Vector := [D1.Value, D2.Value, L.Value, others => 0.0];
      U   : constant Vector :=
        [D1.Std_Dev, D2.Std_Dev, L.Std_Dev, others => 0.0];
      W   : constant Duals := Vars (X);
      B   : constant Dual := W (1) / W (2);
      T   : constant Dual := W (3) / W (1);
      T2  : constant Dual := T * T;
      Phi : constant Dual :=
        1.01 - T * 0.624 + T2 * 0.30 - T2 * T * 0.074 + T2 * T2 * 0.0070;
      Om2 : constant Dual := 1.0 - B * B;
      Lm  : constant Limits :=
        [Between ("d1", 0.0, D2.Value),
         Between ("d2", D1.Value, Real'Safe_Last),
         Above ("l", 0.0),
         others => <>];
   begin
      return
        Run
          (Lift (Plain_Diffuser.Diffuser_Curved (D1.Value, D2.Value, L.Value)),
           X,
           U,
           3,
           Lm,
           R,
           Phi * (1.43 - B * B * 1.3) * Om2 * Om2);
   end Diffuser_Curved;

   function Diffuser_Pipe_Reducer
     (D1, D2, L, Fd1, Fd2 : Measured; R : Correlation := Identity)
      return Call_Result
   is
      X  : constant Vector :=
        [D1.Value, D2.Value, L.Value, Fd1.Value, Fd2.Value, others => 0.0];
      U  : constant Vector :=
        [D1.Std_Dev,
         D2.Std_Dev,
         L.Std_Dev,
         Fd1.Std_Dev,
         Fd2.Std_Dev,
         others => 0.0];
      W  : constant Duals := Vars (X);
      Z  : constant Dual := (W (2) - W (1)) / (W (3) * 1.2);
      B  : constant Dual := W (1) / W (2);
      B2 : constant Dual := B * B;
      Lm : constant Limits :=
        [Between ("d1", 0.0, D2.Value),
         Between ("d2", D1.Value, Real'Safe_Last),
         Above ("l", 0.0),
         Above ("fd1", 0.0),
         Above ("fd2", 0.0),
         others => <>];
   begin
      return
        Run
          (Lift
             (Plain_Diffuser.Diffuser_Pipe_Reducer
                (D1.Value, D2.Value, L.Value, Fd1.Value, Fd2.Value)),
           X,
           U,
           5,
           Lm,
           R,
           W (4)
           * W (3)
           / W (1)
           * 0.20
           + W (4) * W (3) * 1.2 * Sqrt (1.0 + Z * Z) / (W (2) * 8.0)
           + W (5) * (W (3) / W (2)) * B2 * B2 * 0.20);
   end Diffuser_Pipe_Reducer;

   --  Meter functions. The gradient of each is written out as slopes, as in
   --  the Rust crate; a gradient is built only when the plain call passed.

   Seam_D : constant Real := 0.07112;

   function Beta_Limits
     (D, D_O : Real;
      Third  : Limit := (others => <>);
      Fourth : Limit := (others => <>);
      Fifth  : Limit := (others => <>);
      Sixth  : Limit := (others => <>)) return Limits
   is ([Above ("d", D_O),
        Between ("d_o", 0.0, D),
        Third,
        Fourth,
        Fifth,
        Sixth,
        others => <>]);

   function Isa_Slopes (D, D_O, Re : Real) return Vector is
      B     : constant Real := D_O / D;
      Q     : constant Real := Powf (1.0e6 / Re, 1.15);
      Slope : constant Real := 0.00175 * B * B - 0.0033 * Powf (B, 4.15);
      Db    : constant Real :=
        -0.2262 * 4.1 * Powf (B, 3.1)
        - (0.0035 * B - 0.0033 * 4.15 * Powf (B, 3.15)) * Q;
   begin
      return [-Db * B / D, Db / D, Slope * 1.15 * Q / Re, others => 0.0];
   end Isa_Slopes;

   function Long_Radius_Slopes (D, D_O, Re : Real) return Vector is
      B  : constant Real := D_O / D;
      Rt : constant Real := Sqrt (B * 1.0e6 / Re);
      Db : constant Real := -0.00653 * Rt / (2.0 * B);
   begin
      return [-Db * B / D, Db / D, 0.00653 * Rt / (2.0 * Re), others => 0.0];
   end Long_Radius_Slopes;

   function Venturi_Slopes (D, D_O : Real) return Vector is
      B  : constant Real := D_O / D;
      Db : constant Real := -0.196 * 4.5 * Powf (B, 3.5);
   begin
      return [-Db * B / D, Db / D, others => 0.0];
   end Venturi_Slopes;

   --  Slopes of the expansibility of a nozzle for (d, p1, p2, kappa) with
   --  the ratio beta already folded in: element 1 is the slope for beta.
   function Nozzle_Exp_Slopes (Eps, B, P1, P2, Kp : Real) return Vector is
      U      : constant Real := (P1 - P2) / P1;
      Small  : constant Boolean := U < 1.0e-7;
      B4     : constant Real := B * B * B * B;
      Om4    : constant Real := 1.0 - B4;
      T      : constant Real := (if Small then 0.0 else Ln_1p (-U));
      G      : constant Real := Exp (2.0 * T / Kp);
      H      : constant Real := Exp (T * (Kp - 1.0) / Kp);
      W      : constant Real := -Exp_M1 (T * (Kp - 1.0) / Kp);
      Den    : constant Real := 1.0 - B4 * G;
      S_Beta : constant Real :=
        (if Small
         then 0.0
         else -4.0 * B * B * B / Om4 + 4.0 * B * B * B * G / Den);
      Dt     : constant Real :=
        (if Small
         then 0.0
         else
           2.0 / Kp + 2.0 * B4 * G / (Kp * Den) - H * (Kp - 1.0) / (Kp * W));
      S_U    : constant Real :=
        (if Small
         then -1.5 / Kp - 2.0 * B4 / (Kp * Om4)
         else -Dt / (1.0 - U) - 1.0 / U);
      S_K    : constant Real :=
        (if Small
         then 0.0
         else
           1.0
           / Kp
           - 1.0 / (Kp - 1.0)
           - 2.0 * T / (Kp * Kp)
           - B4 * G * 2.0 * T / (Kp * Kp) / Den
           - H * T / (Kp * Kp * W));
      Half   : constant Real := Eps / 2.0;
   begin
      return
        [Half * S_Beta,
         Half * S_U * P2 / (P1 * P1),
         -Half * S_U / P1,
         Half * S_K,
         others => 0.0];
   end Nozzle_Exp_Slopes;

   function Orifice_Exp_Slopes (D, D_O, P1, P2, Kp : Real) return Vector is
      B    : constant Real := D_O / D;
      B4   : constant Real := Powf (B, 4.0);
      Poly : constant Real := 0.351 + 0.256 * B4 + 0.93 * B4 * B4;
      L    : constant Real := Ln (P2 / P1);
      E    : constant Real := Exp (L / Kp);
      Db   : constant Real :=
        -(1.024 * B * B * B + 7.44 * Powf (B, 7.0)) * (1.0 - E);
   begin
      return
        [-Db * B / D,
         Db / D,
         -Poly * E / (Kp * P1),
         Poly * E / (Kp * P2),
         -Poly * E * L / (Kp * Kp),
         others => 0.0];
   end Orifice_Exp_Slopes;

   function Loss_Terms (B, C : Real) return Loss_Parts is
      B2  : constant Real := B * B;
      B3  : constant Real := B2 * B;
      Om4 : constant Real := 1.0 - B2 * B2;
      Cb  : constant Real := C * B2;
      Q   : constant Real := Sqrt (Om4 + Cb * Cb);
   begin
      return
        (Om4  => Om4,
         Q    => Q,
         Cb   => Cb,
         Om_B => -4.0 * B3,
         Q_B  => (-4.0 * B3 + 4.0 * C * C * B3) / (2.0 * Q),
         Cb_B => 2.0 * C * B,
         Q_C  => Cb * B2 / Q,
         Cb_C => B2);
   end Loss_Terms;

   --  Slopes of the Reader-Harris/Gallagher coefficient for (d, d_o, re_d).
   --  Small selects the term that is added below the seam at d = 0.07112 m.
   function Coefficient_Slopes
     (D, D_O, Re : Real; Arrangement : Taps; Small : Boolean) return Vector
   is
      B     : constant Real := D_O / D;
      L1    : constant Real :=
        (case Arrangement is
           when Corner       => 0.0,
           when D_And_Half_D => 1.0,
           when Flange       => 0.0254 / D);
      L2    : constant Real :=
        (case Arrangement is
           when Corner       => 0.0,
           when D_And_Half_D => 0.47,
           when Flange       => 0.0254 / D);
      Dl1   : constant Real := (if Arrangement = Flange then -L1 / D else 0.0);
      Dl2   : constant Real := (if Arrangement = Flange then -L2 / D else 0.0);
      A     : constant Real := Powf (19_000.0 * B / Re, 0.8);
      A_B   : constant Real := 0.8 * A / B;
      A_Re  : constant Real := -0.8 * A / Re;
      T2    : constant Real := 0.000_521 * Powf (1.0e6 * B / Re, 0.7);
      Bb    : constant Real := 0.0188 + 0.0063 * A;
      Pw    : constant Real := Powf (B, 3.5);
      Qq    : constant Real := Powf (1.0e6 / Re, 0.3);
      Tap   : constant Real :=
        0.043 + 0.08 * Exp (-10.0 * L1) - 0.123 * Exp (-7.0 * L1);
      Tap_L : constant Real :=
        -0.8 * Exp (-10.0 * L1) + 0.861 * Exp (-7.0 * L1);
      F     : constant Real := 1.0 - 0.11 * A;
      B4    : constant Real := Powf (B, 4.0);
      Om4   : constant Real := 1.0 - B4;
      G     : constant Real := B4 / Om4;
      G_B   : constant Real := 4.0 * Powf (B, 3.0) / (Om4 * Om4);
      M2    : constant Real := 2.0 * L2 / (1.0 - B);
      E     : constant Real := M2 - 0.8 * Powf (M2, 1.1);
      E_M   : constant Real := 1.0 - 0.88 * Powf (M2, 0.1);
      M2_B  : constant Real := 2.0 * L2 / ((1.0 - B) * (1.0 - B));
      M2_L  : constant Real := 2.0 / (1.0 - B);
      C_B   : Real :=
        0.0522
        * B
        - 1.728 * Powf (B, 7.0)
        + 0.7 * T2 / B
        + 0.0063 * A_B * Pw * Qq
        + Bb * 3.5 * Pw / B * Qq
        + Tap * (-0.11 * A_B) * G
        + Tap * F * G_B
        - 0.031 * (E_M * M2_B * Powf (B, 1.3) + E * 1.3 * Powf (B, 0.3));
      C_Re  : constant Real :=
        -0.7 * T2 / Re
        + 0.0063 * A_Re * Pw * Qq
        - Bb * Pw * 0.3 * Qq / Re
        + Tap * (-0.11 * A_Re) * G;
      C_L1  : constant Real := Tap_L * F * G;
      C_L2  : constant Real := -0.031 * E_M * M2_L * Powf (B, 1.3);
      C_D   : Real := 0.0;
   begin
      if Small then
         C_B := C_B - 0.011 * (2.8 - D / 0.0254);
         C_D := -0.011 * (0.75 - B) / 0.0254;
      end if;
      return
        [-C_B * B / D + C_D + C_L1 * Dl1 + C_L2 * Dl2,
         C_B / D,
         C_Re,
         others => 0.0];
   end Coefficient_Slopes;

   function Isa_1932_Nozzle_Coefficient
     (D, D_O, Re_D : Measured; R : Correlation := Identity) return Call_Result
   is
      X : constant Vector := [D.Value, D_O.Value, Re_D.Value, others => 0.0];
      U : constant Vector :=
        [D.Std_Dev, D_O.Std_Dev, Re_D.Std_Dev, others => 0.0];
      L : constant Limits :=
        Beta_Limits (D.Value, D_O.Value, Above ("re_d", 0.0));
      P : constant Plain_Nozzle.N.Result :=
        Plain_Nozzle.Isa_1932_Nozzle_Coefficient
          (D.Value, D_O.Value, Re_D.Value);
   begin
      return
        Run
          (Lift (P),
           X,
           U,
           3,
           L,
           R,
           Grad
             (0.0,
              (if P.Success
               then Isa_Slopes (D.Value, D_O.Value, Re_D.Value)
               else Zeros)));
   end Isa_1932_Nozzle_Coefficient;

   function Long_Radius_Nozzle_Coefficient
     (D, D_O, Re_D : Measured; R : Correlation := Identity) return Call_Result
   is
      X : constant Vector := [D.Value, D_O.Value, Re_D.Value, others => 0.0];
      U : constant Vector :=
        [D.Std_Dev, D_O.Std_Dev, Re_D.Std_Dev, others => 0.0];
      L : constant Limits :=
        Beta_Limits (D.Value, D_O.Value, Above ("re_d", 0.0));
      P : constant Plain_Nozzle.N.Result :=
        Plain_Nozzle.Long_Radius_Nozzle_Coefficient
          (D.Value, D_O.Value, Re_D.Value);
   begin
      return
        Run
          (Lift (P),
           X,
           U,
           3,
           L,
           R,
           Grad
             (0.0,
              (if P.Success
               then Long_Radius_Slopes (D.Value, D_O.Value, Re_D.Value)
               else Zeros)));
   end Long_Radius_Nozzle_Coefficient;

   function Venturi_Nozzle_Coefficient
     (D, D_O : Measured; R : Correlation := Identity) return Call_Result
   is
      X : constant Vector := [D.Value, D_O.Value, others => 0.0];
      U : constant Vector := [D.Std_Dev, D_O.Std_Dev, others => 0.0];
      L : constant Limits := Beta_Limits (D.Value, D_O.Value);
      P : constant Plain_Nozzle.N.Result :=
        Plain_Nozzle.Venturi_Nozzle_Coefficient (D.Value, D_O.Value);
   begin
      return
        Run
          (Lift (P),
           X,
           U,
           2,
           L,
           R,
           Grad
             (0.0,
              (if P.Success
               then Venturi_Slopes (D.Value, D_O.Value)
               else Zeros)));
   end Venturi_Nozzle_Coefficient;

   function Nozzle_Expansibility
     (D, D_O, P1, P2, Kappa : Measured; R : Correlation := Identity)
      return Call_Result
   is
      X : constant Vector :=
        [D.Value, D_O.Value, P1.Value, P2.Value, Kappa.Value, others => 0.0];
      U : constant Vector :=
        [D.Std_Dev,
         D_O.Std_Dev,
         P1.Std_Dev,
         P2.Std_Dev,
         Kappa.Std_Dev,
         others => 0.0];
      L : constant Limits :=
        Beta_Limits
          (D.Value,
           D_O.Value,
           Above ("p1", Real'Max (P2.Value, 0.0)),
           Between ("p2", 0.0, P1.Value),
           Above ("kappa", 1.0));
      P : constant Plain_Nozzle.N.Result :=
        Plain_Nozzle.Nozzle_Expansibility
          (D.Value, D_O.Value, P1.Value, P2.Value, Kappa.Value);
      B : constant Real := D_O.Value / D.Value;
      S : constant Vector :=
        (if P.Success
         then Nozzle_Exp_Slopes (P.Value, B, P1.Value, P2.Value, Kappa.Value)
         else Zeros);
   begin
      return
        Run
          (Lift (P),
           X,
           U,
           5,
           L,
           R,
           Grad
             (0.0,
              [-S (1) * B / D.Value,
               S (1) / D.Value,
               S (2),
               S (3),
               S (4),
               others => 0.0]));
   end Nozzle_Expansibility;

   function Orifice_Expansibility
     (D, D_O, P1, P2, Kappa : Measured; R : Correlation := Identity)
      return Call_Result
   is
      X : constant Vector :=
        [D.Value, D_O.Value, P1.Value, P2.Value, Kappa.Value, others => 0.0];
      U : constant Vector :=
        [D.Std_Dev,
         D_O.Std_Dev,
         P1.Std_Dev,
         P2.Std_Dev,
         Kappa.Std_Dev,
         others => 0.0];
      L : constant Limits :=
        Beta_Limits
          (D.Value,
           D_O.Value,
           Above ("p1", Real'Max (P2.Value, 0.0)),
           Between ("p2", 0.0, P1.Value),
           Above ("kappa", 0.0));
      P : constant Plain_Orifice.N.Result :=
        Plain_Orifice.Orifice_Expansibility
          (D.Value, D_O.Value, P1.Value, P2.Value, Kappa.Value);
   begin
      return
        Run
          (Lift (P),
           X,
           U,
           5,
           L,
           R,
           Grad
             (0.0,
              (if P.Success
               then
                 Orifice_Exp_Slopes
                   (D.Value, D_O.Value, P1.Value, P2.Value, Kappa.Value)
               else Zeros)));
   end Orifice_Expansibility;

   function Orifice_Pressure_Loss
     (D, D_O, C, Dp : Measured; R : Correlation := Identity) return Call_Result
   is
      X  : constant Vector :=
        [D.Value, D_O.Value, C.Value, Dp.Value, others => 0.0];
      U  : constant Vector :=
        [D.Std_Dev, D_O.Std_Dev, C.Std_Dev, Dp.Std_Dev, others => 0.0];
      L  : constant Limits :=
        Beta_Limits (D.Value, D_O.Value, Above ("c", 0.0), Above ("dp", 0.0));
      P  : constant Plain_Orifice.N.Result :=
        Plain_Orifice.Orifice_Pressure_Loss
          (D.Value, D_O.Value, C.Value, Dp.Value);
      B  : constant Real := D_O.Value / D.Value;
      T  : constant Loss_Parts :=
        (if P.Success then Loss_Terms (B, C.Value) else (others => 0.0));
      S  : constant Real := T.Q + T.Cb;
      F  : constant Real := T.Om4 / (S * S) * Dp.Value;
      Fb : constant Real :=
        Dp.Value
        * (T.Om_B / (S * S) - 2.0 * T.Om4 * (T.Q_B + T.Cb_B) / (S * S * S));
      Fc : constant Real :=
        Dp.Value * (-2.0 * T.Om4 * (T.Q_C + T.Cb_C) / (S * S * S));
   begin
      return
        Run
          (Lift (P),
           X,
           U,
           4,
           L,
           R,
           Grad
             (0.0,
              (if P.Success
               then
                 [-Fb * B / D.Value,
                  Fb / D.Value,
                  Fc,
                  F / Dp.Value,
                  others => 0.0]
               else Zeros)));
   end Orifice_Pressure_Loss;

   function Orifice_Loss_Coefficient
     (D, D_O, C : Measured; R : Correlation := Identity) return Call_Result
   is
      X   : constant Vector := [D.Value, D_O.Value, C.Value, others => 0.0];
      U   : constant Vector :=
        [D.Std_Dev, D_O.Std_Dev, C.Std_Dev, others => 0.0];
      L   : constant Limits :=
        Beta_Limits (D.Value, D_O.Value, Above ("c", 0.0));
      P   : constant Plain_Orifice.N.Result :=
        Plain_Orifice.Orifice_Loss_Coefficient (D.Value, D_O.Value, C.Value);
      B   : constant Real := D_O.Value / D.Value;
      T   : constant Loss_Parts :=
        (if P.Success then Loss_Terms (B, C.Value) else (others => 0.0));
      S   : constant Real := T.Q + T.Cb;
      Den : constant Real := S * T.Cb;
      G   : constant Real := T.Om4 / Den;
      Gb  : constant Real :=
        T.Om_B
        / Den
        - T.Om4 * ((T.Q_B + T.Cb_B) * T.Cb + S * T.Cb_B) / (Den * Den);
      Gc  : constant Real :=
        -T.Om4 * ((T.Q_C + T.Cb_C) * T.Cb + S * T.Cb_C) / (Den * Den);
   begin
      return
        Run
          (Lift (P),
           X,
           U,
           3,
           L,
           R,
           Grad
             (0.0,
              (if P.Success
               then
                 [-2.0 * G * Gb * B / D.Value,
                  2.0 * G * Gb / D.Value,
                  2.0 * G * Gc,
                  others => 0.0]
               else Zeros)));
   end Orifice_Loss_Coefficient;

   function Orifice_Quarter_Circle_Coefficient
     (D, D_O : Measured; R : Correlation := Identity) return Call_Result
   is
      X  : constant Vector := [D.Value, D_O.Value, others => 0.0];
      U  : constant Vector := [D.Std_Dev, D_O.Std_Dev, others => 0.0];
      L  : constant Limits := Beta_Limits (D.Value, D_O.Value);
      P  : constant Plain_Orifice.N.Result :=
        Plain_Orifice.Orifice_Quarter_Circle_Coefficient (D.Value, D_O.Value);
      B  : constant Real := D_O.Value / D.Value;
      Db : constant Real := (4.5252 * B - 2.32316) * B + 0.3309;
   begin
      return
        Run
          (Lift (P),
           X,
           U,
           2,
           L,
           R,
           Grad
             (0.0,
              (if P.Success
               then [-Db * B / D.Value, Db / D.Value, others => 0.0]
               else Zeros)));
   end Orifice_Quarter_Circle_Coefficient;

   function Orifice_Coefficient_From_Loss
     (D, D_O, K : Measured; R : Correlation := Identity) return Call_Result
   is
      X  : constant Vector := [D.Value, D_O.Value, K.Value, others => 0.0];
      U  : constant Vector :=
        [D.Std_Dev, D_O.Std_Dev, K.Std_Dev, others => 0.0];
      L  : constant Limits :=
        Beta_Limits (D.Value, D_O.Value, Above ("k", 0.0));
      P  : constant Plain_Orifice.N.Result :=
        Plain_Orifice.Orifice_Coefficient_From_Loss
          (D.Value, D_O.Value, K.Value);
      B  : constant Real := D_O.Value / D.Value;
      B4 : constant Real := B * B * B * B;
      Sk : constant Real := (if P.Success then Sqrt (K.Value) else 1.0);
      Cc : constant Real :=
        (if P.Success
         then Sqrt ((1.0 - B4) / (B4 * (K.Value + 2.0 * Sk)))
         else 0.0);
      Db : constant Real :=
        0.5 * Cc * (-4.0 * B * B * B / (1.0 - B4) - 4.0 / B);
      Dk : constant Real :=
        -0.5 * Cc * (1.0 + 1.0 / Sk) / (K.Value + 2.0 * Sk);
   begin
      return
        Run
          (Lift (P),
           X,
           U,
           3,
           L,
           R,
           Grad
             (0.0,
              (if P.Success
               then [-Db * B / D.Value, Db / D.Value, Dk, others => 0.0]
               else Zeros)));
   end Orifice_Coefficient_From_Loss;

   --  The orifice coefficient with a corner at d = 0.07112 m. Q is minus d,
   --  so that Low applies for d >= the seam and High below it.
   function Orifice_Coefficient
     (D, D_O, Re_D : Measured; Arrangement : Taps; R : Correlation := Identity)
      return Call_Result
   is
      X     : constant Vector :=
        [D.Value, D_O.Value, Re_D.Value, others => 0.0];
      U     : constant Vector :=
        [D.Std_Dev, D_O.Std_Dev, Re_D.Std_Dev, others => 0.0];
      W     : constant Duals := Vars (X);
      L     : constant Limits :=
        Beta_Limits (D.Value, D_O.Value, Above ("re_d", 0.0));
      P     : constant Plain_Orifice.N.Result :=
        Plain_Orifice.Orifice_Coefficient
          (D.Value, D_O.Value, Re_D.Value, Arrangement);
      Small : constant Vector :=
        (if P.Success
         then
           Coefficient_Slopes
             (D.Value, D_O.Value, Re_D.Value, Arrangement, True)
         else Zeros);
      Large : constant Vector :=
        (if P.Success
         then
           Coefficient_Slopes
             (D.Value, D_O.Value, Re_D.Value, Arrangement, False)
         else Zeros);
   begin
      return
        Run_Seam
          (Lift (P),
           X,
           U,
           3,
           L,
           R,
           W (1) * (-1.0),
           -Seam_D,
           Grad (0.0, Large),
           Grad (0.0, Small),
           0.0,
           "d");
   end Orifice_Coefficient;

   function Meter_Slopes
     (Instrument : Meter; D, D_O, Re : Real; Small : Boolean)
      return Coefficient
   is
      Plain_O : constant Plain_Orifice.N.Result :=
        Plain_Orifice.Orifice_Coefficient
          (D,
           D_O,
           Re,
           (if Instrument.Kind = Orifice
            then Instrument.Arrangement
            else Corner));
      Plain_I : constant Plain_Nozzle.N.Result :=
        Plain_Nozzle.Isa_1932_Nozzle_Coefficient (D, D_O, Re);
      Plain_L : constant Plain_Nozzle.N.Result :=
        Plain_Nozzle.Long_Radius_Nozzle_Coefficient (D, D_O, Re);
      Plain_V : constant Plain_Nozzle.N.Result :=
        Plain_Nozzle.Venturi_Nozzle_Coefficient (D, D_O);
   begin
      case Instrument.Kind is
         when Orifice            =>
            return
              (C => (if Plain_O.Success then Plain_O.Value else Zero),
               G =>
                 Coefficient_Slopes
                   (D, D_O, Re, Instrument.Arrangement, Small));

         when Isa_1932_Nozzle    =>
            return
              (C => (if Plain_I.Success then Plain_I.Value else Zero),
               G => Isa_Slopes (D, D_O, Re));

         when Long_Radius_Nozzle =>
            return
              (C => (if Plain_L.Success then Plain_L.Value else Zero),
               G => Long_Radius_Slopes (D, D_O, Re));

         when Venturi_Nozzle     =>
            return
              (C => (if Plain_V.Success then Plain_V.Value else Zero),
               G => Venturi_Slopes (D, D_O));
      end case;
   end Meter_Slopes;

   --  Slopes of the mass flow (Mass is True) or of the pressure drop for
   --  X = (d, d_o, load, rho, mu, epsilon). The mass flow uses the implicit
   --  slopes at the converged flow, never a derivative of the loop.
   function Flow_Slopes
     (Instrument : Meter;
      X          : Vector;
      Mass       : Boolean;
      Small      : Boolean;
      Flow_Value : Real) return Vector
   is
      D    : constant Real := X (1);
      D_O  : constant Real := X (2);
      Load : constant Real := X (3);
      Rho  : constant Real := X (4);
      Mu   : constant Real := X (5);
      Eps  : constant Real := X (6);
      B    : constant Real := D_O / D;
      B3   : constant Real := B * B * B;
      Om4  : constant Real := 1.0 - B * B3;
      H_D  : constant Real := -2.0 * B * B3 / (D * Om4);
      H_Do : constant Real := 2.0 / D_O + 2.0 * B3 / (D * Om4);
      Re   : constant Real :=
        4.0 * (if Mass then Flow_Value else Load) / (Pi * D * Mu);
      S    : constant Coefficient :=
        Meter_Slopes (Instrument, D, D_O, Re, Small);
      C    : constant Real := S.C;
      Cd   : constant Real := S.G (1);
      Cdo  : constant Real := S.G (2);
      Cre  : constant Real := S.G (3);
   begin
      if Mass then
         declare
            W   : constant Real := Flow_Value / C;
            Den : constant Real := 1.0 - W * Cre * Re / Flow_Value;
         begin
            return
              [(W * H_D * C + W * (Cd - Cre * Re / D)) / Den,
               (W * H_Do * C + W * Cdo) / Den,
               W * C / (2.0 * Load) / Den,
               W * C / (2.0 * Rho) / Den,
               W * (-Cre * Re / Mu) / Den,
               W * C / Eps / Den,
               others => 0.0];
         end;
      end if;
      declare
         H : constant Real := Eps * (Pi * 0.25) * D_O * D_O / Sqrt (Om4);
         F : constant Real := C * H;
         P : constant Real := (Load / F) * (Load / F) / (2.0 * Rho);
      begin
         return
           [P * (-2.0 * (Cd - Cre * Re / D) / C - 2.0 * H_D),
            P * (-2.0 * Cdo / C - 2.0 * H_Do),
            P * (2.0 / Load - 2.0 * Cre * Re / (Load * C)),
            -P / Rho,
            P * 2.0 * Cre * Re / (C * Mu),
            -2.0 * P / Eps,
            others => 0.0];
      end;
   end Flow_Slopes;

   function Flow_Call
     (Instrument : Meter;
      Plain      : N.Result;
      Flow_Value : Real;
      Mass       : Boolean;
      Load_Name  : String;
      Inputs     : Vector;
      U          : Vector;
      R          : Correlation) return Call_Result
   is
      L     : constant Limits :=
        Beta_Limits
          (Inputs (1),
           Inputs (2),
           Above (Load_Name, 0.0),
           Above ("rho", 0.0),
           Above ("mu", 0.0),
           Between ("epsilon", 0.0, 1.0));
      Ok    : constant Boolean := Plain.Success;
      Large : constant Vector :=
        (if Ok
         then Flow_Slopes (Instrument, Inputs, Mass, False, Flow_Value)
         else Zeros);
      Small : constant Vector :=
        (if Ok and then Instrument.Kind = Orifice
         then Flow_Slopes (Instrument, Inputs, Mass, True, Flow_Value)
         else Zeros);
      W     : constant Duals := Vars (Inputs);
   begin
      if Instrument.Kind = Orifice then
         return
           Run_Seam
             (Plain,
              Inputs,
              U,
              6,
              L,
              R,
              W (1) * (-1.0),
              -Seam_D,
              Grad (0.0, Large),
              Grad (0.0, Small),
              0.0,
              "d");
      end if;
      return Run (Plain, Inputs, U, 6, L, R, Grad (0.0, Large));
   end Flow_Call;

   function Mass_Flow
     (Instrument                   : Meter;
      D, D_O, Dp, Rho, Mu, Epsilon : Measured;
      R                            : Correlation := Identity)
      return Call_Result
   is
      P : constant Plain_Flow.N.Result :=
        Plain_Flow.Mass_Flow
          (Instrument,
           D.Value,
           D_O.Value,
           Dp.Value,
           Rho.Value,
           Mu.Value,
           Epsilon.Value);
   begin
      return
        Flow_Call
          (Instrument,
           Lift (P),
           (if P.Success then P.Value else Zero),
           True,
           "dp",
           [D.Value,
            D_O.Value,
            Dp.Value,
            Rho.Value,
            Mu.Value,
            Epsilon.Value,
            others => 0.0],
           [D.Std_Dev,
            D_O.Std_Dev,
            Dp.Std_Dev,
            Rho.Std_Dev,
            Mu.Std_Dev,
            Epsilon.Std_Dev,
            others => 0.0],
           R);
   end Mass_Flow;

   function Differential_Pressure
     (Instrument                   : Meter;
      D, D_O, Qm, Rho, Mu, Epsilon : Measured;
      R                            : Correlation := Identity)
      return Call_Result
   is
      P : constant Plain_Flow.N.Result :=
        Plain_Flow.Differential_Pressure
          (Instrument,
           D.Value,
           D_O.Value,
           Qm.Value,
           Rho.Value,
           Mu.Value,
           Epsilon.Value);
   begin
      return
        Flow_Call
          (Instrument,
           Lift (P),
           (if P.Success then P.Value else Zero),
           False,
           "qm",
           [D.Value,
            D_O.Value,
            Qm.Value,
            Rho.Value,
            Mu.Value,
            Epsilon.Value,
            others => 0.0],
           [D.Std_Dev,
            D_O.Std_Dev,
            Qm.Std_Dev,
            Rho.Std_Dev,
            Mu.Std_Dev,
            Epsilon.Std_Dev,
            others => 0.0],
           R);
   end Differential_Pressure;
end Ricemath_Fluid_Fittings.Uncertain;
