with Ricemath_Fluid_Fittings.Nozzle;
with Ricemath_Fluid_Fittings.Orifice_Plate;

package body Ricemath_Fluid_Fittings.Flow
  with SPARK_Mode => Off
is
   --  Flow formulas use IEEE arithmetic and elementary functions.
   use N;
   package O is new Orifice_Plate (Real);
   package Z is new Nozzle (Real);
   function F (X : Long_Float) return Real renames From_F64;

   Converge_Reason : constant String :=
     "the meter mass flow fixed point did not converge in 100 steps";

   function From_Orifice (Y : O.N.Result) return Result
   is (if Y.Success
       then (True, No_Value, 0, 0, Y.Value)
       else (False, Y.Fault_Kind, Y.Name_Length, Y.Reason_Length, Y.Fault));
   function From_Nozzle (Y : Z.N.Result) return Result
   is (if Y.Success
       then (True, No_Value, 0, 0, Y.Value)
       else (False, Y.Fault_Kind, Y.Name_Length, Y.Reason_Length, Y.Fault));

   --  The checked 1-b^4 as (1-b)(1+b+b^2+b^3), Horner, with 1-b=(d-d_o)/d.
   function Throat (D, D_O : Real) return Result
   is (if not Is_Finite (D_O) or else D_O <= Zero
       then Invalid ("d_o", Positive_Reason)
       elsif not Is_Finite (D) or else D <= Zero
       then Invalid ("d", Positive_Reason)
       elsif D_O > D
       then Invalid ("d_o", "must not be larger than the other diameter")
       elsif D_O >= D
       then Invalid ("d_o", "must be smaller than the pipe diameter")
       else
         (declare
            B : constant Real := D_O / D;
          begin
            Checked
              (((D - D_O) / D) * (((One * B + One) * B + One) * B + One))));

   function Inputs (Name : String; X, Rho, Mu, Eps : Real) return Result
   is (if not Is_Finite (X) or else X <= Zero
       then Invalid (Name, Positive_Reason)
       elsif not Is_Finite (Rho) or else Rho <= Zero
       then Invalid ("rho", Positive_Reason)
       elsif not Is_Finite (Mu) or else Mu <= Zero
       then Invalid ("mu", Positive_Reason)
       elsif not Is_Finite (Eps) or else Eps <= Zero
       then Invalid ("epsilon", Positive_Reason)
       elsif Eps > One
       then Invalid ("epsilon", "must not be greater than 1")
       else Checked (One));

   function Coefficient (Instrument : Meter; D, D_O, Re : Real) return Result
   is (case Instrument.Kind is
         when Orifice            =>
           From_Orifice
             (O.Orifice_Coefficient (D, D_O, Re, Instrument.Arrangement)),
         when Isa_1932_Nozzle    =>
           From_Nozzle (Z.Isa_1932_Nozzle_Coefficient (D, D_O, Re)),
         when Long_Radius_Nozzle =>
           From_Nozzle (Z.Long_Radius_Nozzle_Coefficient (D, D_O, Re)),
         when Venturi_Nozzle     =>
           From_Nozzle (Z.Venturi_Nozzle_Coefficient (D, D_O)));

   function Reynolds (Q, D, Mu : Real) return Real
   is ((Q * F (4.0)) / ((Pi * D) * Mu));

   function Head (D_O, Eps, Om4 : Real) return Real
   is (Eps * ((Pi * F (0.25)) * D_O * D_O) / Sqrt (Om4));

   function Mass_Flow
     (Instrument : Meter; D, D_O, Dp, Rho, Mu, Expansibility : Real)
      return Result
   is
      Gap : constant Result := Throat (D, D_O);
   begin
      if Instrument.Kind /= Orifice then
         return Withdrawn;
      end if;
      if not Gap.Success then
         return Gap;
      end if;
      declare
         Bad : constant Result := Inputs ("dp", Dp, Rho, Mu, Expansibility);
      begin
         if not Bad.Success then
            return Bad;
         end if;
      end;
      declare
         H : constant Real := Head (D_O, Expansibility, Gap.Value);
         W : constant Real := H * Sqrt (F (2.0) * Dp * Rho);
         Q : Real := W;
      begin
         for Step in 1 .. 100 loop
            declare
               C : constant Result :=
                 Coefficient (Instrument, D, D_O, Reynolds (Q, D, Mu));
            begin
               if not C.Success then
                  return C;
               end if;
               declare
                  Next : constant Real := W * C.Value;
               begin
                  if abs (Next - Q) <= F (4.0) * Epsilon * Next then
                     return Checked (Next);
                  end if;
                  Q := Next;
               end;
            end;
         end loop;
      end;
      return
        (False,
         No_Convergence,
         0,
         Converge_Reason'Length,
         (No_Convergence, 0, Converge_Reason'Length, Converge_Reason));
   end Mass_Flow;

   function Differential_Pressure
     (Instrument : Meter; D, D_O, Qm, Rho, Mu, Expansibility : Real)
      return Result
   is
      Gap : constant Result := Throat (D, D_O);
   begin
      if Instrument.Kind /= Orifice then
         return Withdrawn;
      end if;
      if not Gap.Success then
         return Gap;
      end if;
      declare
         Bad : constant Result := Inputs ("qm", Qm, Rho, Mu, Expansibility);
      begin
         if not Bad.Success then
            return Bad;
         end if;
      end;
      declare
         H : constant Real := Head (D_O, Expansibility, Gap.Value);
         C : constant Result :=
           Coefficient (Instrument, D, D_O, Reynolds (Qm, D, Mu));
      begin
         if not C.Success then
            return C;
         end if;
         declare
            Area : constant Real := C.Value * H;
            V    : constant Real := Qm / Area;
         begin
            return Checked ((V * V) / (F (2.0) * Rho));
         end;
      end;
   end Differential_Pressure;
end Ricemath_Fluid_Fittings.Flow;
