with Ada.Characters.Handling;
with Ada.Text_IO;

package body Fixture_Support is
   use Ada.Strings.Unbounded;
   Tab    : constant Character := ASCII.HT;
   Header : constant String :=
     "function"
     & Tab
     & "a1"
     & Tab
     & "a2"
     & Tab
     & "a3"
     & Tab
     & "a4"
     & Tab
     & "a5"
     & Tab
     & "a6"
     & Tab
     & "a7"
     & Tab
     & "error"
     & Tab
     & "o"
     & Tab
     & "scale"
     & Tab
     & "k"
     & Tab
     & "x"
     & Tab
     & "mono"
     & Tab
     & "group";

   procedure Fail (Line : Positive; Message : String)
   with No_Return;
   procedure Fail (Line : Positive; Message : String) is
      Image : constant String := Line'Image;
   begin
      raise Fixture_Error
        with "line " & Image (2 .. Image'Last) & ": " & Message;
   end Fail;

   function Number (Field : String; Line : Positive) return Numeric is
      Lower : constant String := Ada.Characters.Handling.To_Lower (Field);
   begin
      if Field = "-" then
         return (Kind => Absent);
      elsif Lower = "nan" then
         return (Kind => Not_A_Number);
      elsif Lower = "inf" or Lower = "+inf" then
         return (Kind => Positive_Infinity);
      elsif Lower = "-inf" then
         return (Kind => Negative_Infinity);
      end if;
      return (Finite, Long_Float'Value (Field));
   exception
      when Constraint_Error =>
         Fail (Line, "bad number '" & Field & "'");
   end Number;

   function Required (Field : String; Line : Positive) return Long_Float;
   function Required (Field : String; Line : Positive) return Long_Float is
      N : constant Numeric := Number (Field, Line);
   begin
      if N.Kind /= Finite then
         Fail (Line, "expected finite number");
      end if;
      return N.Value;
   end Required;

   function Parse (Text : String; Line : Positive) return Row is
      Fields : array (1 .. 15) of Unbounded_String;
      Start  : Positive := Text'First;
      Column : Positive := 1;
      R      : Row;
   begin
      for I in Text'Range loop
         if Text (I) = Tab then
            if Column = Fields'Last then
               Fail (Line, "too many fields");
            end if;
            Fields (Column) := To_Unbounded_String (Text (Start .. I - 1));
            Column := Column + 1;
            Start := I + 1;
         end if;
      end loop;
      if Column /= Fields'Last then
         Fail (Line, "expected 15 fields");
      end if;
      Fields (Column) := To_Unbounded_String (Text (Start .. Text'Last));
      R.Line := Line;
      R.Function_Name := Fields (1);
      for I in R.Args'Range loop
         R.Args (I) := Number (To_String (Fields (I + 1)), Line);
         if R.Args (I).Kind /= Absent then
            R.Argument_Count := R.Argument_Count + 1;
         end if;
      end loop;
      R.Error_Text := Fields (9);
      if R.Error_Text = "-" then
         R.Oracle := Required (To_String (Fields (10)), Line);
         R.Scale := Required (To_String (Fields (11)), Line);
         R.K := Required (To_String (Fields (12)), Line);
      end if;
      R.X := Number (To_String (Fields (13)), Line);
      R.Mono := Fields (14);
      R.Group := Fields (15);
      return R;
   end Parse;

   procedure Read (Path : String; Visit : not null access procedure (R : Row))
   is
      File        : Ada.Text_IO.File_Type;
      Line        : Natural := 0;
      Have_Header : Boolean := False;
      procedure Consume (Text : String);
      procedure Consume (Text : String) is
      begin
         if Text'Length > 0 and then Text (Text'First) = '#' then
            return;
         end if;
         if not Have_Header then
            if Text /= Header then
               Fail (Line, "invalid column header");
            end if;
            Have_Header := True;
         else
            Visit (Parse (Text, Line));
         end if;
      end Consume;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Text : constant String := Ada.Text_IO.Get_Line (File);
         begin
            Line := Line + 1;
            if Text'Length > 0 and then Text (Text'Last) = ASCII.CR then
               Consume (Text (Text'First .. Text'Last - 1));
            else
               Consume (Text);
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      if not Have_Header then
         Fail (Positive'Max (1, Line), "missing header");
      end if;
   exception
      when others =>
         if Ada.Text_IO.Is_Open (File) then
            Ada.Text_IO.Close (File);
         end if;
         raise;
   end Read;

   procedure Reset (State : in out Replay_State) is
   begin
      State.Last.Clear;
   end Reset;

   procedure Check
     (R : Row; Y, Epsilon : Long_Float; State : in out Replay_State)
   is
      Bound : constant Long_Float := R.K * (Epsilon * R.Scale);
      Group : constant String := To_String (R.Group);
      Step  : Long_Float;
   begin
      if not (abs (Y - R.Oracle) <= Bound) then
         Fail (R.Line, "route O");
      end if;
      if R.X.Kind not in Finite | Absent then
         Fail (R.Line, "route X");
      end if;
      if R.X.Kind = Finite
        and then not (abs (Y - R.X.Value)
                      <= Bound + abs (R.X.Value - R.Oracle))
      then
         Fail (R.Line, "route X");
      end if;
      if R.Mono /= "-" then
         if State.Last.Contains (Group) then
            declare
               Previous : constant Sample := State.Last.Element (Group);
            begin
               Step := Y - Previous.Y;
               if R.Mono /= "up" then
                  Step := -Step;
               end if;
               if not (-Step <= 2.0 * Long_Float'Max (Bound, Previous.Bound))
               then
                  Fail (R.Line, "route P");
               end if;
            end;
         end if;
         State.Last.Include (Group, (Y, Bound));
      end if;
   end Check;
   procedure Replay (Path, Function_Name : String; Report : out Replay_Report)
   is
      use Ricemath_Fluid_Fittings;
      State : Replay_State;
      procedure Visit (R : Row);
      procedure Visit (R : Row) is
      begin
         if R.Function_Name /= Function_Name then
            return;
         end if;
         Report.Rows := Report.Rows + 1;
         declare
            Got : constant N.Result := Evaluate (R);
         begin
            if R.Error_Text = "-" then
               if not Got.Success then
                  Fail (R.Line, "unexpected error");
               end if;
               Check (R, N.To_F64 (Got.Value), N.To_F64 (N.Epsilon), State);
               if R.X.Kind /= Absent then
                  Report.X_Rows := Report.X_Rows + 1;
               end if;
            else
               Report.Error_Rows := Report.Error_Rows + 1;
               if Got.Success then
                  Fail (R.Line, "expected error");
               end if;
               declare
                  Want : constant String :=
                    (case Got.Fault.Kind is
                       when Invalid_Input  => "InvalidInput:" & Got.Fault.Name,
                       when No_Value       => "NoValue",
                       when No_Convergence => "NoConvergence");
               begin
                  if R.Error_Text /= Want then
                     Fail (R.Line, "wrong error kind or argument");
                  end if;
               end;
            end if;
         end;
      end Visit;
   begin
      Report := (others => 0);
      Read (Path, Visit'Access);
      if Report.Rows = 0 then
         Fail (1, "no rows for " & Function_Name);
      end if;
   end Replay;
end Fixture_Support;
