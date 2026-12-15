with Ada.Containers.Indefinite_Hashed_Maps;
with Ada.Strings.Hash;
with Ada.Strings.Fixed;
with Ada.Strings.Maps;
with Ada.Exceptions;

package body Replay is
   use Ricemath_Fluid_Fittings;
   type Previous is record
      Value, Bound : Long_Float;
   end record;
   package History is new
     Ada.Containers.Indefinite_Hashed_Maps
       (String,
        Previous,
        Ada.Strings.Hash,
        "=");

   function Within (Got, Expected, Bound : Long_Float) return Boolean
   is (Fixtures.Is_Finite (Got)
       and then Fixtures.Is_Finite (Expected)
       and then abs (Got - Expected) <= Bound);

   function Error_Matches (Want : String; Got : N.Result) return Boolean
   is (not Got.Success
       and then (case Got.Fault.Kind is
                   when No_Value       => Want = "NoValue",
                   when No_Convergence => Want = "NoConvergence",
                   when Invalid_Input  =>
                     Want = "InvalidInput:" & Got.Fault.Name));

   procedure Check_Routes
     (Fields : Fixtures.Fields.Vector;
      Y      : Long_Float;
      Last   : in out History.Map;
      Stats  : in out Report);
   procedure Check_Routes
     (Fields : Fixtures.Fields.Vector;
      Y      : Long_Float;
      Last   : in out History.Map;
      Stats  : in out Report)
   is
      O     : constant Long_Float := Fixtures.Number (Fields (10));
      Scale : constant Long_Float := Fixtures.Number (Fields (11));
      K     : constant Long_Float := Fixtures.Number (Fields (12));
      Unit  : constant Long_Float := Long_Float (N.Epsilon) * Scale;
      Bound : constant Long_Float := K * Unit;
      X     : constant Long_Float :=
        (if Fields (13) = "-" then 0.0 else Fixtures.Number (Fields (13)));
   begin
      if not Within (Y, O, Bound) then
         raise Replay_Error with "route O";
      end if;
      if Unit > 0.0 then
         Stats.Worst := Long_Float'Max (Stats.Worst, abs (Y - O) / Unit);
      end if;
      if Fields (13) /= "-" then
         Stats.X_Rows := Stats.X_Rows + 1;
         if not Within (Y, X, Bound + abs (X - O)) then
            raise Replay_Error with "route X";
         end if;
      end if;
      if Fields (14) /= "-" then
         if Last.Contains (Fields (15)) then
            declare
               Prior : constant Previous := Last.Element (Fields (15));
               Step  : constant Long_Float :=
                 (if Fields (14) = "up"
                  then Y - Prior.Value
                  else Prior.Value - Y);
            begin
               if not (-Step <= 2.0 * Long_Float'Max (Bound, Prior.Bound)) then
                  raise Replay_Error with "route P";
               end if;
            end;
         end if;
         Last.Include (Fields (15), (Y, Bound));
      end if;
   end Check_Routes;

   procedure Check_Row
     (Item  : Fixtures.Row;
      Call  : not null access function (Args : Arguments) return N.Result;
      Last  : in out History.Map;
      Stats : in out Report);
   procedure Check_Row
     (Item  : Fixtures.Row;
      Call  : not null access function (Args : Arguments) return N.Result;
      Last  : in out History.Map;
      Stats : in out Report)
   is
      Args  : Arguments (1 .. 7);
      Count : Natural := 0;
   begin
      for I in 2 .. 8 loop
         if Item.Values (I) /= "-" then
            Count := Count + 1;
            Args (Count) := N.Real (Fixtures.Number (Item.Values (I)));
         end if;
      end loop;
      declare
         Got  : constant N.Result := Call (Args (1 .. Count));
         Want : constant String := Item.Values (9);
      begin
         Stats.Rows := Stats.Rows + 1;
         if not Got.Success then
            Stats.Error_Rows := Stats.Error_Rows + 1;
            if not Error_Matches (Want, Got) then
               raise Replay_Error with "error mismatch";
            end if;
         elsif Want /= "-" then
            raise Replay_Error with "unexpected value";
         else
            Check_Routes (Item.Values, Long_Float (Got.Value), Last, Stats);
         end if;
      end;
   end Check_Row;

   function Run
     (Data : Fixtures.Table;
      Name : String;
      Call : not null access function (Args : Arguments) return N.Result)
      return Report
   is
      Stats  : Report;
      Last   : History.Map;
      Header : constant String :=
        Ada.Strings.Fixed.Translate
          ("function a1 a2 a3 a4 a5 a6 a7 error o scale k x mono group",
           Ada.Strings.Maps.To_Mapping (" ", [1 => ASCII.HT]));
      use type Fixtures.Fields.Vector;
   begin
      if Data.Columns /= Fixtures.Parse (Header).Columns then
         raise Replay_Error with "column line";
      end if;
      for Item of Data.Rows loop
         if Item.Values (1) = Name then
            begin
               Check_Row (Item, Call, Last, Stats);
            exception
               when
                 E : Replay_Error | Fixtures.Fixture_Error | Constraint_Error
               =>
                  raise Replay_Error
                    with
                      Name
                      & ": line"
                      & Positive'Image (Item.Line)
                      & ": "
                      & Ada.Exceptions.Exception_Message (E);
            end;
         end if;
      end loop;
      if Stats.Rows = 0 then
         raise Replay_Error with "no rows of " & Name;
      end if;
      return Stats;
   end Run;
end Replay;
