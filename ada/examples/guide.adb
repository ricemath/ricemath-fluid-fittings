with Ada.Characters.Latin_1;
with Ada.Long_Float_Text_IO;
with Ada.Strings;
with Ada.Strings.Fixed;
with Ricemath_Fluid_Fittings;
with Ricemath_Fluid_Fittings.Flow;
with Ricemath_Fluid_Fittings.Valve;

package body Guide
  with SPARK_Mode => Off
is
   --  The example of docs/ada.md uses text output and IEEE arithmetic.
   use Ricemath_Fluid_Fittings;
   package Valve_64 is new Ricemath_Fluid_Fittings.Valve (Long_Float);
   package Flow_64 is new Ricemath_Fluid_Fittings.Flow (Long_Float);
   LF : constant Character := Ada.Characters.Latin_1.LF;

   function Image (Value : Long_Float) return String;

   function Image (Value : Long_Float) return String is
      Text : String (1 .. 24);
   begin
      Ada.Long_Float_Text_IO.Put (Text, Value, Aft => 4, Exp => 0);
      return Ada.Strings.Fixed.Trim (Text, Ada.Strings.Both);
   end Image;

   function Output return String is
      Gauge : constant Meter := (Kind => Orifice, Arrangement => Flange);
      K     : constant Valve_64.N.Result := Valve_64.Cv_To_K (10.0, 0.1);
      Flow  : constant Flow_64.N.Result :=
        Flow_64.Mass_Flow (Gauge, 0.1, 0.05, 20_000.0, 998.0, 0.001, 1.0);
      Bad   : constant Valve_64.N.Result := Valve_64.Cv_To_K (0.0, 0.1);
   begin
      return
        "Cv_To_K (10) = "
        & (if K.Success then Image (K.Value) else Display (K.Fault))
        & LF
        & "Mass_Flow = "
        & (if Flow.Success then Image (Flow.Value) else Display (Flow.Fault))
        & " kg/s"
        & LF
        & "Cv_To_K (0) failed: "
        & (if Bad.Success then "no error" else Display (Bad.Fault));
   end Output;
end Guide;
