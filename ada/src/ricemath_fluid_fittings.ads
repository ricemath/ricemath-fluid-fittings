package Ricemath_Fluid_Fittings
  with SPARK_Mode => On
is
   Version : constant String := "0.1.1";

   type Error_Kind is (Invalid_Input, No_Value, No_Convergence);
   --  Length discriminants keep error values free of heap allocation.
   type Error
     (Kind          : Error_Kind;
      Name_Length   : Natural;
      Reason_Length : Natural)
   is record
      Reason : String (1 .. Reason_Length);
      case Kind is
         when Invalid_Input =>
            Name : String (1 .. Name_Length);

         when No_Value | No_Convergence =>
            null;
      end case;
   end record;

   function Display (Fault : Error) return String
   with
     Pre =>
       Fault.Reason_Length <= Natural'Last - 16
       and then (if Fault.Kind = Invalid_Input
                 then
                   Fault.Name_Length
                   <= Natural'Last - 16 - Fault.Reason_Length);

   type Batch_Error_Kind is (Length_Mismatch);
   type Batch_Error (Kind : Batch_Error_Kind := Length_Mismatch) is record
      case Kind is
         when Length_Mismatch =>
            Expected : Natural;
            Found    : Natural;
      end case;
   end record;

   function Display (Fault : Batch_Error) return String;

   type Taps is (Corner, Flange, D_And_Half_D);
   type Meter_Kind is
     (Orifice, Isa_1932_Nozzle, Long_Radius_Nozzle, Venturi_Nozzle);
   type Meter (Kind : Meter_Kind := Orifice) is record
      case Kind is
         when Orifice =>
            Arrangement : Taps;

         when others =>
            null;
      end case;
   end record;
end Ricemath_Fluid_Fittings;
