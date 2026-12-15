with Ada.Numerics;

package body Ricemath_Fluid_Fittings.Bend
  with SPARK_Mode => Off
is
   --  Bend formulas require IEEE arithmetic and elementary functions.
   use N;
   Positive_Reason    : constant String := "must be finite and greater than 0";
   Nonnegative_Reason : constant String := "must be finite and at least 0";
   Angle_Reason       : constant String :=
     "must be finite, greater than 0 and at most 180";
   function Invalid (Name, Reason : String) return Result;
   function Invalid (Name, Reason : String) return Result is
   begin
      return
        (False,
         Invalid_Input,
         Name'Length,
         Reason'Length,
         (Invalid_Input, Name'Length, Reason'Length, Reason, Name));
   end Invalid;
   function No_Result return Result;
   function No_Result return Result is
      Reason : constant String :=
        "the result is not a finite value of the type";
   begin
      return
        (False,
         No_Value,
         0,
         Reason'Length,
         (No_Value, 0, Reason'Length, Reason));
   end No_Result;
   function Checked (X : Real) return Result;
   function Checked (X : Real) return Result is
   begin
      if not Is_Finite (X) then
         return No_Result;
      end if;
      return (True, No_Value, 0, 0, X);
   end Checked;

   function Bend_Rounded (D, Rc, Angle, Fd : Real) return Result is
      R, A, S : Real;
   begin
      if not Is_Finite (D) or else D <= Zero then
         return Invalid ("d", Positive_Reason);
      end if;
      if not Is_Finite (Rc) or else Rc <= Zero then
         return Invalid ("rc", Positive_Reason);
      end if;
      if not Is_Finite (Angle)
        or else Angle <= Zero
        or else Angle > From_F64 (180.0)
      then
         return Invalid ("angle", Angle_Reason);
      end if;
      if not Is_Finite (Fd) or else Fd < Zero then
         return Invalid ("fd", Nonnegative_Reason);
      end if;
      R := Rc / D;
      A := Angle * Pi / From_F64 (180.0);
      S := Sin (A / Two);
      return
        Checked
          (Fd
           * A
           * R
           + (From_F64 (0.10) + From_F64 (2.4) * Fd) * S
           + From_F64 (6.6)
             * Fd
             * (Sqrt (S) + S)
             / Powf (R, Angle / From_F64 (45.0)));
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return No_Result;
   end Bend_Rounded;

   function Bend_Miter (Angle : Real) return Result is
      S : Real;
   begin
      if not Is_Finite (Angle)
        or else Angle <= Zero
        or else Angle > From_F64 (180.0)
      then
         return Invalid ("angle", Angle_Reason);
      end if;
      S := Sin (Angle * Pi / From_F64 (360.0));
      return Checked (From_F64 (0.42) * S + From_F64 (2.56) * (S * S * S));
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return No_Result;
   end Bend_Miter;
end Ricemath_Fluid_Fittings.Bend;
