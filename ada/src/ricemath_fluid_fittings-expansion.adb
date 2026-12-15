package body Ricemath_Fluid_Fittings.Expansion
  with SPARK_Mode => Off
is
   --  Expansion uses IEEE floating-point arithmetic.
   use N;
   function Expansion_Sudden (D1, D2 : Real) return Result
   is (if not Is_Finite (D1) or else D1 <= Zero
       then Invalid ("d1", Positive_Reason)
       elsif not Is_Finite (D2) or else D2 <= Zero
       then Invalid ("d2", Positive_Reason)
       elsif D1 > D2
       then Invalid ("d1", "must not be larger than the other diameter")
       else
         (declare
            Om2 : constant Real := ((D2 - D1) / D2) * (One * (D1 / D2) + One);
          begin
            Checked (Om2 * Om2)));
end Ricemath_Fluid_Fittings.Expansion;
