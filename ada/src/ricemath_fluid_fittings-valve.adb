with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Fluid_Fittings.Valve
  with SPARK_Mode => Off
is
   --  Valve formulas use IEEE arithmetic and elementary functions.
   use N;
   package Double_Math is new
     Ada.Numerics.Generic_Elementary_Functions (Long_Float);

   --  A runtime value: each f64 operation rounds, as in the Rust constants.
   function Run (X : Long_Float) return Long_Float
   is (X);
   function F (X : Long_Float) return Real renames From_F64;

   Gallon_M3 : constant Long_Float := Run (0.003_785_411_784);
   Psi_Pa    : constant Long_Float :=
     Run (0.453_592_37) * Run (9.806_65) / (Run (0.0254) * Run (0.0254));
   Kv_Per_Cv : constant Real :=
     Real
       (Run (60.0)
        * Gallon_M3
        * Double_Math.Sqrt (Run (100_000.0) / Psi_Pa));
   Kv_Area   : constant Real := Real (Run (900.0) * Pi_64);

   function Positive (Name : String; X : Real) return Result
   is (if Is_Finite (X) and then X > Zero
       then Checked (X)
       else Invalid (Name, Positive_Reason));

   function Cv_To_Kv (Cv : Real) return Result
   is (declare
         Check : constant Result := Positive ("cv", Cv);
       begin
         (if Check.Success then Checked (Cv * Kv_Per_Cv) else Check));

   function Kv_To_Cv (Kv : Real) return Result
   is (declare
         Check : constant Result := Positive ("kv", Kv);
       begin
         (if Check.Success then Checked (Kv / Kv_Per_Cv) else Check));

   function K_To_Kv (K, D : Real) return Result
   is (declare
         First  : constant Result := Positive ("k", K);
         Second : constant Result := Positive ("d", D);
       begin
         (if not First.Success
          then First
          elsif not Second.Success
          then Second
          else Checked (Kv_Area * D * D * Sqrt (F (200.0) / K))));

   function Kv_To_K (Kv, D : Real) return Result
   is (declare
         First  : constant Result := Positive ("kv", Kv);
         Second : constant Result := Positive ("d", D);
       begin
         (if not First.Success
          then First
          elsif not Second.Success
          then Second
          else
            (declare
               Q : constant Real := Kv_Area * D * D / Kv;
             begin
               Checked (F (200.0) * (Q * Q)))));

   function K_To_Cv (K, D : Real) return Result
   is (declare
         Flow : constant Result := K_To_Kv (K, D);
       begin
         (if Flow.Success then Checked (Flow.Value / Kv_Per_Cv) else Flow));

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
               Kv : constant Result := Checked (Cv * Kv_Per_Cv);
             begin
               (if Kv.Success then Kv_To_K (Kv.Value, D) else Kv))));
end Ricemath_Fluid_Fittings.Valve;
