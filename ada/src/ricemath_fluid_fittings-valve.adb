package body Ricemath_Fluid_Fittings.Valve
  with SPARK_Mode => Off
is
   --  Valve formulas use IEEE arithmetic and elementary functions.
   use N;

   --  A runtime value: each f64 operation rounds, as in the Rust constants.
   function Run (X : Long_Float) return Long_Float
   is (X);
   function F (X : Long_Float) return Real renames From_F64;

   Gallon_M3 : constant Long_Float := Run (0.003_785_411_784);
   Psi_Pa    : constant Long_Float :=
     Run (0.453_592_37) * Run (9.806_65) / (Run (0.0254) * Run (0.0254));
   Gpm_M3s   : constant Long_Float := Gallon_M3 / Run (60.0);
   Head_Pa   : constant Long_Float := Run (2.0) * Psi_Pa / Run (1000.0);

   function Positive (Name : String; X : Real) return Result
   is (if Is_Finite (X) and then X > Zero
       then Checked (X)
       else Invalid (Name, Positive_Reason));

   --  The four Kv functions are withdrawn: every input gives the error.
   function Cv_To_Kv (Cv : Real) return Result is
      pragma Unreferenced (Cv);
   begin
      return Withdrawn;
   end Cv_To_Kv;

   function Kv_To_Cv (Kv : Real) return Result is
      pragma Unreferenced (Kv);
   begin
      return Withdrawn;
   end Kv_To_Cv;

   function K_To_Kv (K, D : Real) return Result is
      pragma Unreferenced (K, D);
   begin
      return Withdrawn;
   end K_To_Kv;

   function Kv_To_K (Kv, D : Real) return Result is
      pragma Unreferenced (Kv, D);
   begin
      return Withdrawn;
   end Kv_To_K;

   --  v = Cv gal/min over the pipe area; K = 2 dp / (rho v^2), 1 psi, 1000.
   function K_To_Cv (K, D : Real) return Result
   is (declare
         First  : constant Result := Positive ("k", K);
         Second : constant Result := Positive ("d", D);
       begin
         (if not First.Success
          then First
          elsif not Second.Success
          then Second
          else
            (declare
               V : constant Real := Sqrt (F (Head_Pa) / K);
             begin
               Checked (V * (Pi * F (0.25) * D * D) / F (Gpm_M3s)))));

   function Cv_To_K (Cv, D : Real) return Result
   is (declare
         First  : constant Result := Positive ("cv", Cv);
         Second : constant Result := Positive ("d", D);
       begin
         (if not First.Success
          then First
          elsif not Second.Success
          then Second
          else
            (declare
               V : constant Real := Cv * F (Gpm_M3s) / (Pi * F (0.25) * D * D);
             begin
               Checked (F (Head_Pa) / (V * V)))));
end Ricemath_Fluid_Fittings.Valve;
