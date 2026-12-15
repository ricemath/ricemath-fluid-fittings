with Ada.Containers.Indefinite_Ordered_Maps;
with Ada.Strings.Unbounded;
with Ricemath_Fluid_Fittings;

package Fixture_Support
  with SPARK_Mode => Off
is
   --  Fixture tests use host floating-point arithmetic and file I/O.
   use Ada.Strings.Unbounded;
   type Number_Kind is
     (Finite, Not_A_Number, Positive_Infinity, Negative_Infinity, Absent);
   --  Tags preserve IEEE special inputs without invalid Ada scalar values.
   type Numeric (Kind : Number_Kind := Absent) is record
      case Kind is
         when Finite =>
            Value : Long_Float;

         when others =>
            null;
      end case;
   end record;
   type Arguments is array (1 .. 7) of Numeric;
   type Row is record
      Line             : Positive := 1;
      Function_Name    : Unbounded_String;
      Args             : Arguments;
      Error_Text       : Unbounded_String;
      Oracle, Scale, K : Long_Float := 0.0;
      X                : Numeric;
      Mono, Group      : Unbounded_String;
   end record;
   Fixture_Error : exception;
   function Number (Field : String; Line : Positive) return Numeric;
   function Parse (Text : String; Line : Positive) return Row;
   procedure Read (Path : String; Visit : not null access procedure (R : Row));

   type Replay_State is private;
   procedure Check
     (R : Row; Y, Epsilon : Long_Float; State : in out Replay_State);
   type Replay_Report is record
      Rows, Error_Rows, X_Rows : Natural := 0;
   end record;
   --  Evaluate supplies "-" on success, or the fixture error kind and name.
   --  Each replay has fresh monotonic state and filters by function name.
   generic
      with package N is new Ricemath_Fluid_Fittings.Numerics (<>);
      with
        procedure Evaluate
          (R : Row; Value : out N.Real; Error_Text : out Unbounded_String);
   procedure Replay (Path, Function_Name : String; Report : out Replay_Report);
private
   type Sample is record
      Y, Bound : Long_Float;
   end record;
   package Samples is new
     Ada.Containers.Indefinite_Ordered_Maps (String, Sample);
   type Replay_State is record
      Last : Samples.Map;
   end record;
end Fixture_Support;
