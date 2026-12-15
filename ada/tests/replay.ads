with Fixtures;
with Ricemath_Fluid_Fittings;

generic
   with package N is new Ricemath_Fluid_Fittings.Numerics (<>);
package Replay with SPARK_Mode => Off is
   --  Fixture comparisons use IEEE arithmetic and test-only containers.
   type Arguments is array (Positive range <>) of N.Real;
   type Report is record
      Rows, Error_Rows, X_Rows : Natural := 0;
      Worst                    : Long_Float := 0.0;
   end record;
   Replay_Error : exception;
   function Within (Got, Expected, Bound : Long_Float) return Boolean;
   function Run
     (Data : Fixtures.Table;
      Name : String;
      Call : not null access function (Args : Arguments) return N.Result)
      return Report;
end Replay;
