package body Ricemath_Fluid_Fittings.Bend
  with SPARK_Mode => Off
is
   --  Bend formulas require IEEE arithmetic and elementary functions.
   use N;
   function F (X : Long_Float) return Real renames From_F64;
   function Bend_Rounded (D, Rc, Angle, Fd : Real) return Result
   is (if not Is_Finite (D) or else D <= Zero
       then Invalid ("d", Positive_Reason)
       elsif not Is_Finite (Rc) or else Rc <= Zero
       then Invalid ("rc", Positive_Reason)
       elsif not Is_Finite (Angle)
         or else Angle <= Zero
         or else Angle > F (180.0)
       then Invalid ("angle", Angle_Reason)
       elsif not Is_Finite (Fd) or else Fd < Zero
       then Invalid ("fd", Nonnegative_Reason)
       else
         (declare
            R : constant Real := Rc / D;
            A : constant Real := Angle * Pi / F (180.0);
            S : constant Real := Sin (A / Two);
          begin
            Checked
              (Fd
               * A
               * R
               + (F (0.10) + F (2.4) * Fd) * S
               + F (6.6) * Fd * (Sqrt (S) + S) / Powf (R, Angle / F (45.0)))));
   function Bend_Miter (Angle : Real) return Result
   is (if not Is_Finite (Angle) or else Angle <= Zero or else Angle > F (180.0)
       then Invalid ("angle", Angle_Reason)
       else
         (declare
            S : constant Real := Sin (Angle * Pi / F (360.0));
          begin
            Checked (F (0.42) * S + F (2.56) * (S * S * S))));
end Ricemath_Fluid_Fittings.Bend;
