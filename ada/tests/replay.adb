with Ada.Containers.Indefinite_Vectors;
with Ada.Strings.Unbounded;
with Ada.Exceptions;

package body Replay is
   use Ada.Strings.Unbounded;
   use Ricemath_Fluid_Fittings;
   type Previous is record
      Group        : Unbounded_String;
      Value, Bound : Long_Float;
   end record;
   package History is new
     Ada.Containers.Indefinite_Vectors (Positive, Previous);

   function Within (Got, Expected, Bound : Long_Float) return Boolean
   is (Fixtures.Is_Finite (Got)
       and then Fixtures.Is_Finite (Expected)
       and then abs (Got - Expected) <= Bound);

   function Error_Matches (Want : String; Got : N.Result) return Boolean;
   function Error_Matches (Want : String; Got : N.Result) return Boolean is
   begin
      if Got.Success then
         return False;
      elsif Want = "NoValue" then
         return Got.Fault.Kind = No_Value;
      elsif Want = "NoConvergence" then
         return Got.Fault.Kind = No_Convergence;
      else
         return
           Want'Length >= 13
           and then Want (Want'First .. Want'First + 12) = "InvalidInput:"
           and then Got.Fault.Kind = Invalid_Input
           and then Got.Fault.Name = Want (Want'First + 13 .. Want'Last);
      end if;
   end Error_Matches;

   procedure Check_Routes
     (Fields : Fixtures.Fields.Vector;
      Y      : Long_Float;
      Last   : in out History.Vector;
      Stats  : in out Report);
   procedure Check_Routes
     (Fields : Fixtures.Fields.Vector;
      Y      : Long_Float;
      Last   : in out History.Vector;
      Stats  : in out Report)
   is
      O     : constant Long_Float := Fixtures.Number (Fields (10)).Value;
      Scale : constant Long_Float := Fixtures.Number (Fields (11)).Value;
      K     : constant Long_Float := Fixtures.Number (Fields (12)).Value;
      Unit  : constant Long_Float := Long_Float (N.Epsilon) * Scale;
      Bound : constant Long_Float := K * Unit;
      X     : constant Fixtures.Optional_Number :=
        Fixtures.Number (Fields (13));
   begin
      if not Within (Y, O, Bound) then
         raise Replay_Error with "route O";
      end if;
      if Unit > 0.0 then
         Stats.Worst := Long_Float'Max (Stats.Worst, abs (Y - O) / Unit);
      end if;
      if X.Present then
         Stats.X_Rows := Stats.X_Rows + 1;
         if not Within (Y, X.Value, Bound + abs (X.Value - O)) then
            raise Replay_Error with "route X";
         end if;
      end if;
      if Fields (14) /= "-" then
         for Prior of Last loop
            if To_String (Prior.Group) = Fields (15) then
               declare
                  Step : constant Long_Float :=
                    (if Fields (14) = "up"
                     then Y - Prior.Value
                     else Prior.Value - Y);
               begin
                  if not (-Step <= 2.0 * Long_Float'Max (Bound, Prior.Bound))
                  then
                     raise Replay_Error with "route P";
                  end if;
                  Prior.Value := Y;
                  Prior.Bound := Bound;
                  return;
               end;
            end if;
         end loop;
         Last.Append (Previous'(To_Unbounded_String (Fields (15)), Y, Bound));
      end if;
   end Check_Routes;

   procedure Check_Row
     (Item  : Fixtures.Row;
      Call  : not null access function (Args : Arguments) return N.Result;
      Last  : in out History.Vector;
      Stats : in out Report);
   procedure Check_Row
     (Item  : Fixtures.Row;
      Call  : not null access function (Args : Arguments) return N.Result;
      Last  : in out History.Vector;
      Stats : in out Report)
   is
      Args  : Arguments (1 .. 7);
      Count : Natural := 0;
   begin
      for I in 2 .. 8 loop
         declare
            Num : constant Fixtures.Optional_Number :=
              Fixtures.Number (Item.Values (I));
         begin
            if Num.Present then
               Count := Count + 1;
               Args (Count) := N.Real (Num.Value);
            end if;
         end;
      end loop;
      declare
         Got  : constant N.Result := Call (Args (1 .. Count));
         Want : constant String := Item.Values (9);
      begin
         Stats.Rows := Stats.Rows + 1;
         if Want /= "-" then
            Stats.Error_Rows := Stats.Error_Rows + 1;
            if not Error_Matches (Want, Got) then
               raise Replay_Error with "error mismatch";
            end if;
         elsif not Got.Success then
            raise Replay_Error with "unexpected error";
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
      Stats : Report;
      Last  : History.Vector;
   begin
      declare
         Expected : constant Fixtures.Fields.Vector :=
           Fixtures.Parse
             ("function"
              & ASCII.HT
              & "a1"
              & ASCII.HT
              & "a2"
              & ASCII.HT
              & "a3"
              & ASCII.HT
              & "a4"
              & ASCII.HT
              & "a5"
              & ASCII.HT
              & "a6"
              & ASCII.HT
              & "a7"
              & ASCII.HT
              & "error"
              & ASCII.HT
              & "o"
              & ASCII.HT
              & "scale"
              & ASCII.HT
              & "k"
              & ASCII.HT
              & "x"
              & ASCII.HT
              & "mono"
              & ASCII.HT
              & "group")
             .Columns;
         use type Fixtures.Fields.Vector;
      begin
         if Data.Columns /= Expected then
            raise Replay_Error with "column line";
         end if;
      end;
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
