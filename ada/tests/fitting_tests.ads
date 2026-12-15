with AUnit.Test_Suites;
with AUnit.Test_Fixtures;

package Fitting_Tests
  with SPARK_Mode => Off
is
   --  Tests use IEEE arithmetic and fixture I/O.
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
private
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Replay_32 (T : in out Test);
   procedure Replay_64 (T : in out Test);
   procedure Properties (T : in out Test);
end Fitting_Tests;
