package body Ricemath_Fluid_Fittings
  with SPARK_Mode => On
is
   function Display (Fault : Error) return String is
   begin
      case Fault.Kind is
         when Invalid_Input  =>
            return "invalid input " & Fault.Name & ": " & Fault.Reason;

         when No_Value       =>
            return "no value: " & Fault.Reason;

         when No_Convergence =>
            return "no convergence: " & Fault.Reason;
      end case;
   end Display;

   function Display (Fault : Batch_Error) return String is
      --  Natural'Image has one leading space. Rust prints no leading space.
      Found    : constant String := Natural'Image (Fault.Found);
      Expected : constant String := Natural'Image (Fault.Expected);
   begin
      return
        "slice length "
        & Found (2 .. Found'Last)
        & " differs from "
        & Expected (2 .. Expected'Last);
   end Display;
end Ricemath_Fluid_Fittings;
