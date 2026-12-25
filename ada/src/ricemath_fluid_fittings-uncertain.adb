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
      Var : Real := Zero;
   begin
      for I in 1 .. Count loop
         for J in 1 .. Count loop
            Var := Var + G (I) * G (J) * U (I) * U (J) * R (I, J);
         end loop;
      end loop;
      return (if Var > Zero then Sqrt (Var) else Zero);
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
          Deviation => Deviation_Of (F.D, U, Count, R),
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
      X     : constant Vector := [Cv.Value, others => 0.0];
      U     : constant Vector := [Cv.Std_Dev, others => 0.0];
      --  The conversion is linear: the slope is the plain value at one.
      Slope : constant N.Result := Lift (Plain_Valve.Cv_To_Kv (1.0));
      L     : constant Limits := [Above ("cv", 0.0), others => <>];
      W     : constant Duals := Vars (X);
   begin
      return
        Run
          (Lift (Plain_Valve.Cv_To_Kv (Cv.Value)),
           X,
           U,
           1,
           L,
           R,
           W (1) * Slope.Value);
   end Cv_To_Kv;

   function Kv_To_Cv
     (Kv : Measured; R : Correlation := Identity) return Call_Result
   is
      X     : constant Vector := [Kv.Value, others => 0.0];
      U     : constant Vector := [Kv.Std_Dev, others => 0.0];
      Slope : constant N.Result := Lift (Plain_Valve.Kv_To_Cv (1.0));
      L     : constant Limits := [Above ("kv", 0.0), others => <>];
      W     : constant Duals := Vars (X);
   begin
      return
        Run
          (Lift (Plain_Valve.Kv_To_Cv (Kv.Value)),
           X,
           U,
           1,
           L,
           R,
           W (1) * Slope.Value);
   end Kv_To_Cv;

   function K_To_Kv
     (K, D : Measured; R : Correlation := Identity) return Call_Result
   is
      X    : constant Vector := [K.Value, D.Value, others => 0.0];
      U    : constant Vector := [K.Std_Dev, D.Std_Dev, others => 0.0];
      --  Kv = area * d * d * sqrt (200 / k); area from the plain value.
      Area : constant N.Result := Lift (Plain_Valve.K_To_Kv (200.0, 1.0));
      L    : constant Limits :=
        [Above ("k", 0.0), Above ("d", 0.0), others => <>];
      W    : constant Duals := Vars (X);
   begin
      return
        Run
          (Lift (Plain_Valve.K_To_Kv (K.Value, D.Value)),
           X,
           U,
           2,
           L,
           R,
           Area.Value * (W (2) * W (2)) * Sqrt (200.0 / W (1)));
   end K_To_Kv;
   function Kv_To_K
     (Kv, D : Measured; R : Correlation := Identity) return Call_Result
   is
      X    : constant Vector := [Kv.Value, D.Value, others => 0.0];
      U    : constant Vector := [Kv.Std_Dev, D.Std_Dev, others => 0.0];
      Area : constant N.Result := Lift (Plain_Valve.K_To_Kv (200.0, 1.0));
      L    : constant Limits :=
        [Above ("kv", 0.0), Above ("d", 0.0), others => <>];
      W    : constant Duals := Vars (X);
      Q    : constant Dual := Area.Value * (W (2) * W (2)) / W (1);
   begin
      return
        Run
          (Lift (Plain_Valve.Kv_To_K (Kv.Value, D.Value)),
           X,
           U,
           2,
           L,
           R,
           200.0 * (Q * Q));
   end Kv_To_K;

   function K_To_Cv
     (K, D : Measured; R : Correlation := Identity) return Call_Result
   is
      X    : constant Vector := [K.Value, D.Value, others => 0.0];
      U    : constant Vector := [K.Std_Dev, D.Std_Dev, others => 0.0];
      Area : constant N.Result := Lift (Plain_Valve.K_To_Kv (200.0, 1.0));
      Per  : constant N.Result := Lift (Plain_Valve.Cv_To_Kv (1.0));
      L    : constant Limits :=
        [Above ("k", 0.0), Above ("d", 0.0), others => <>];
      W    : constant Duals := Vars (X);
   begin
      return
        Run
          (Lift (Plain_Valve.K_To_Cv (K.Value, D.Value)),
           X,
           U,
           2,
           L,
           R,
           Area.Value * (W (2) * W (2)) * Sqrt (200.0 / W (1)) / Per.Value);
   end K_To_Cv;

   function Cv_To_K
     (Cv, D : Measured; R : Correlation := Identity) return Call_Result
   is
      X    : constant Vector := [Cv.Value, D.Value, others => 0.0];
      U    : constant Vector := [Cv.Std_Dev, D.Std_Dev, others => 0.0];
      Area : constant N.Result := Lift (Plain_Valve.K_To_Kv (200.0, 1.0));
      Per  : constant N.Result := Lift (Plain_Valve.Cv_To_Kv (1.0));
      L    : constant Limits :=
        [Above ("cv", 0.0), Above ("d", 0.0), others => <>];
      W    : constant Duals := Vars (X);
      Q    : constant Dual :=
        Area.Value * (W (2) * W (2)) / (W (1) * Per.Value);
   begin
      return
        Run
          (Lift (Plain_Valve.Cv_To_K (Cv.Value, D.Value)),
           X,
           U,
           2,
           L,
           R,
           200.0 * (Q * Q));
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
      Cs    : constant array (1 .. 3) of Real := [20.0, 60.0, 0.5];
      Qs    : constant Duals :=
        [1 => W (3), 2 => W (3), 3 => W (1) / W (2), others => K (0.0)];
      Proj  : constant array (1 .. 3) of Vector :=
        [[D1.Value, D2.Value, 20.0, Fd.Value, others => 0.0],
         [D1.Value, D2.Value, 60.0, Fd.Value, others => 0.0],
         [D2.Value * 0.5, D2.Value, Angle.Value, Fd.Value, others => 0.0]];
      Mask0 : Seam_Mask := 0;
      Near  : Seam_Mask := 0;
      First : Natural := 0;
      Gone  : Output;
   begin
      if not Pre.Success then
         return Pre;
      elsif not Plain.Success then
         return Failed (Plain.Fault);
      end if;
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
      declare
         Nominal : constant Dual := Conical_Formula (X, Mask0);
         Best    : Dual := Nominal;
         Best_U  : Real := -One;
         Differs : Boolean := False;
         Step    : Real := Zero;
      begin
         if Near = 0 then
            return Run (Plain, X, U, 4, Lm, R, Nominal);
         end if;
         for Sub in Seam_Mask loop
            if (Sub and not Near) = 0 then
               declare
                  Cand : constant Dual :=
                    Conical_Formula (X, (Mask0 and not Near) or Sub);
                  Uc   : Real;
               begin
                  if not Finite (Cand) then
                     Gone.Why (1 .. Seam_Reason'Length) := Seam_Reason;
                     Gone.Why_Len := Seam_Reason'Length;
                     return (True, No_Value, 0, 0, Gone, 4, Zeros);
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
         if not Differs then
            return Run (Plain, X, U, 4, Lm, R, Nominal);
         end if;
         for S in 1 .. 3 loop
            if (Near and Seam_Mask (2**(S - 1))) /= 0 then
               declare
                  Bit  : constant Seam_Mask := Seam_Mask (2**(S - 1));
                  Base : constant Seam_Mask := Mask0 and not Bit;
                  A    : constant Dual := Conical_Formula (Proj (S), Base);
                  Bb   : constant Dual :=
                    Conical_Formula (Proj (S), Base or Bit);
               begin
                  if not (Is_Finite (A.V) and then Is_Finite (Bb.V)) then
                     Gone.Why (1 .. Seam_Reason'Length) := Seam_Reason;
                     Gone.Why_Len := Seam_Reason'Length;
                     return (True, No_Value, 0, 0, Gone, 4, Zeros);
                  end if;
                  Step := Real'Max (Step, abs (A.V - Bb.V));
               end;
            end if;
         end loop;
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
         Gone.Why (1 .. Seam_Reason'Length) := Seam_Reason;
         Gone.Why_Len := Seam_Reason'Length;
         return (True, No_Value, 0, 0, Gone, 4, Zeros);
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
end Ricemath_Fluid_Fittings.Uncertain;
