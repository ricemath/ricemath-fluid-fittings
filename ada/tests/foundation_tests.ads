with AUnit.Test_Fixtures;

package Foundation_Tests is
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Version_Matches (T : in out Test);
   procedure Error_Text (T : in out Test);
   procedure Public_Data (T : in out Test);
end Foundation_Tests;
