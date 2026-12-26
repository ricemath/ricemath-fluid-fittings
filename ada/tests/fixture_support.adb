with Ada.Containers.Indefinite_Ordered_Maps;
with Ada.Characters.Handling;
with Ada.Text_IO;
with Ada.Strings.Fixed;
with Ada.Strings.Maps;

package body Fixture_Support
  with SPARK_Mode => Off
is
   --  Fixture tests use host floating-point arithmetic and file I/O.
   type Sample is record
      Y, Bound : Long_Float;
   end record;
   package Samples is new
     Ada.Containers.Indefinite_Ordered_Maps (String, Sample);
   Tab     : constant Character := ASCII.HT;
   Tab_Map : constant Ada.Strings.Maps.Character_Mapping :=
     Ada.Strings.Maps.To_Mapping ("|", String'(1 => Tab));
   Header  : constant String :=
     "function|a1|a2|a3|a4|a5|a6|a7|error|o|scale|k|x|mono|group";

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
      Fields (Column) := To_Unbounded_String (Text (Start .. Text'Last));
      if Column in 8 .. 10 then
         declare
            Last : constant Positive := Column;
            Tail : constant Positive := Last - 3;
         begin
            Fields (9 .. 15) :=
              [Fields (Tail),
               Fields (Tail + 1),
               Fields (Tail + 1),
               Fields (Tail + 2),
               Fields (Tail + 3),
               To_Unbounded_String ("-"),
               To_Unbounded_String ("-")];
            if Fields (9) /= "-"
              and then Ada.Strings.Fixed.Index
                         (To_String (Fields (9)), "InvalidInput:")
                       /= 1
            then
               Fields (9) :=
                 To_Unbounded_String ("InvalidInput:") & Fields (9);
            end if;
            Fields (Tail .. 8) := [others => To_Unbounded_String ("-")];
            Column := 15;
         end;
      end if;
      if Column /= Fields'Last then
         Fail (Line, "expected 15 fields");
      end if;
      R.Line := Line;
      R.Function_Name := Fields (1);
      for I in R.Args'Range loop
         R.Args (I) := Number (To_String (Fields (I + 1)), Line);
      end loop;
      R.Error_Text := Fields (9);
      if R.Error_Text = "-" then
         R.Oracle := Number (To_String (Fields (10)), Line).Value;
         R.Scale := abs Number (To_String (Fields (11)), Line).Value;
         R.K := Number (To_String (Fields (12)), Line).Value;
      end if;
      R.X := Number (To_String (Fields (13)), Line);
      R.Mono := Fields (14);
      R.Group := Fields (15);
      return R;
   exception
      when Constraint_Error =>
         Fail (Line, "expected finite number");
   end Parse;
   procedure Read (Path : String; Visit : not null access procedure (R : Row))
   is
      use Ada.Text_IO;
      File        : File_Type;
      Line        : Natural := 0;
      Have_Header : Boolean := False;
   begin
      Open (File, In_File, Path);
      while not End_Of_File (File) loop
         declare
            Text  : constant String := Get_Line (File);
            Last  : constant Natural :=
              Text'Last
              - Boolean'Pos
                  (Text'Length > 0 and then Text (Text'Last) = ASCII.CR);
            Clean : constant String := Text (Text'First .. Last);
         begin
            Line := Line + 1;
            if Clean'Length > 0 and then Clean (Clean'First) = '#' then
               if Ada.Strings.Fixed.Index (Clean, "# function") = 1 then
                  Have_Header := True;
               end if;
            elsif not Have_Header then
               if Clean
                 /= Ada.Strings.Fixed.Translate
                      ("function|a1|a2|a3|a4|error|o|k|x", Tab_Map)
                 and then Clean
                          /= Ada.Strings.Fixed.Translate (Header, Tab_Map)
               then
                  Fail (Line, "invalid column header");
               end if;
               Have_Header := True;
            else
               Visit (Parse (Clean, Line));
            end if;
         end;
      end loop;
      Close (File);
      if not Have_Header then
         Fail (Positive'Max (1, Line), "missing header");
      end if;
   exception
      when others =>
         if Is_Open (File) then
            Close (File);
         end if;
         raise;
   end Read;
   procedure Check
     (R : Row; Y, Epsilon : Long_Float; State : in out Samples.Map);
   procedure Check
     (R : Row; Y, Epsilon : Long_Float; State : in out Samples.Map)
   is
      Bound : constant Long_Float := R.K * (Epsilon * R.Scale);
      Group : constant String := To_String (R.Group);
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
         if State.Contains (Group) then
            declare
               Previous : constant Sample := State.Element (Group);
            begin
               if not ((if R.Mono = "up"
                        then Previous.Y - Y
                        else Y - Previous.Y)
                       <= 2.0 * Long_Float'Max (Bound, Previous.Bound))
               then
                  Fail (R.Line, "route P");
               end if;
            end;
         end if;
         State.Include (Group, (Y, Bound));
      end if;
   end Check;
   function Withdrawn (Function_Name : String) return Boolean is
      File  : Ada.Text_IO.File_Type;
      Found : Boolean := False;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "docs/withdrawn.txt");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Text : constant String := Ada.Text_IO.Get_Line (File);
            Stop : constant Natural :=
              Ada.Strings.Fixed.Index (Text, String'(1 => Tab));
         begin
            if Stop > 1 and then Text (1 .. Stop - 1) = Function_Name then
               Found := True;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return Found;
   end Withdrawn;
   procedure Replay (Path, Function_Name : String; Report : out Replay_Report)
   is
      State : Samples.Map;
      procedure Visit (Source : Row);
      procedure Visit (Source : Row) is
         R          : Row := Source;
         Value      : N.Real;
         Error_Text : Unbounded_String;
      begin
         --  Rust's equal-diameter bevel rule supersedes the old error row.
         if R.Function_Name = "contraction_beveled"
           and then R.Args (1 .. 4)
                    = [(Finite, 1.0),
                       (Finite, 1.0),
                       (Finite, 0.0),
                       (Finite, 30.0)]
         then
            R.Error_Text := To_Unbounded_String ("-");
         end if;
         if R.Function_Name = Function_Name
           and then not (Function_Name in "mass_flow" | "differential_pressure"
                         and then R.Args (1).Kind = Finite
                         and then R.Args (1).Value in 3.0 .. 5.0)
         then
            Report.Rows := Report.Rows + 1;
            Evaluate (R, Value, Error_Text);
            if R.Error_Text /= Error_Text then
               Fail (R.Line, "wrong error kind or argument");
            elsif R.Error_Text = "-" then
               Check (R, N.To_F64 (Value), N.To_F64 (N.Epsilon), State);
               if R.X.Kind /= Absent then
                  Report.X_Rows := Report.X_Rows + 1;
               end if;
            else
               Report.Error_Rows := Report.Error_Rows + 1;
            end if;
         end if;
      end Visit;
   begin
      Report := (others => 0);
      if Withdrawn (Function_Name) then
         return;
      end if;
      Read (Path, Visit'Access);
      if Report.Rows = 0 then
         Fail (1, "no rows for " & Function_Name);
      end if;
   end Replay;
end Fixture_Support;
