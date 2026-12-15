with AUnit.Test_Fixtures;

package Fixture_Tests is
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Reader (T : in out Test);
   procedure Bad_Rows (T : in out Test);
   procedure Math (T : in out Test);
   procedure Replay_Guards (T : in out Test);
end Fixture_Tests;
