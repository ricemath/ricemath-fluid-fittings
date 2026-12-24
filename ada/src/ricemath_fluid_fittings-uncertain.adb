package body Ricemath_Fluid_Fittings.Uncertain
  with SPARK_Mode => Off
is
   use N;

   function K (X : Real) return Dual
   is (V => X, D => Zeros);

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
   function Lift (P : Plain_Expansion.N.Result) return N.Result
   is (if P.Success
       then Checked (P.Value)
       else (False, P.Fault_Kind, P.Name_Length, P.Reason_Length, P.Fault));

   function Lift (P : Plain_Valve.N.Result) return N.Result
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
      F     : Dual) return Call_Result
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
end Ricemath_Fluid_Fittings.Uncertain;
