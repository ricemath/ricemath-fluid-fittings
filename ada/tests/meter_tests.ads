with AUnit.Test_Suites;
with AUnit.Test_Fixtures;

package Meter_Tests
  with SPARK_Mode => Off
is
   --  Tests use host floating-point arithmetic and fixture I/O.
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
private
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Replay_Both (T : in out Test);
   procedure Properties (T : in out Test);
end Meter_Tests;
