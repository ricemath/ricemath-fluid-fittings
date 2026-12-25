with AUnit.Test_Suites;
with AUnit.Test_Fixtures;

package Uncertain_Tests
  with SPARK_Mode => Off
is
   --  Tests use host floating-point arithmetic.
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
private
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Measured_Basis (T : in out Test);
   procedure Reference_Rows (T : in out Test);
   procedure Plain_Bits (T : in out Test);
   procedure Correlation_And_Notes (T : in out Test);
   procedure Contraction_Diffuser (T : in out Test);
   procedure Meter_Forms (T : in out Test);
end Uncertain_Tests;
