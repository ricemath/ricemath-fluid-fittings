with AUnit.Test_Suites;
with AUnit.Test_Fixtures;

package Doc_Tests
  with SPARK_Mode => Off
is
   --  Tests read docs/ada.md and the sources, and use host text I/O.
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
private
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Example_Code (T : in out Test);
   procedure Example_Output (T : in out Test);
   procedure Every_Function (T : in out Test);
end Doc_Tests;
