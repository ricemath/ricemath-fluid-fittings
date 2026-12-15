with Ada.Unchecked_Conversion;
with Interfaces;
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
   Tab    : constant Character := ASCII.HT;
   Header : constant String :=
     "function|a1|a2|a3|a4|a5|a6|a7|error|o|scale|k|x|mono|group";

   function Bits_32 is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_32, Float);
   function Bits_64 is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);
   function Input (A : Numeric) return N.Real is
      use N;
      U32 : Interfaces.Unsigned_32;
      U64 : Interfaces.Unsigned_64;
   begin
      case A.Kind is
         when Finite            =>
            return From_F64 (A.Value);

         when Not_A_Number      =>
            U32 := 16#7fc0_0000#;
            U64 := 16#7ff8_0000_0000_0000#;

         when Positive_Infinity =>
            U32 := 16#7f80_0000#;
            U64 := 16#7ff0_0000_0000_0000#;

         when Negative_Infinity =>
            U32 := 16#ff80_0000#;
            U64 := 16#fff0_0000_0000_0000#;

         when Absent            =>
            raise Fixture_Error with "missing argument";
      end case;
      return
        (if Real'Machine_Mantissa = 24
         then Real (Bits_32 (U32))
         else Real (Bits_64 (U64)));
   end Input;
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
      if Column = 9 and then Fields (1) = "contraction_beveled" then
         --  Beveled fixtures omit unused arguments, scale and monotonic data.
         Fields (15) := To_Unbounded_String ("-");
         Fields (14) := Fields (15);
         Fields (13) := Fields (9);
         Fields (12) := Fields (8);
         Fields (11) := Fields (7);
         Fields (10) := Fields (7);
         Fields (9) := Fields (6);
         for I in 6 .. 8 loop
            Fields (I) := Fields (15);
         end loop;
         Column := 15;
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
               null;
            elsif not Have_Header then
               if Clean
                 /= "function"
                    & Tab
                    & "a1"
                    & Tab
                    & "a2"
                    & Tab
                    & "a3"
                    & Tab
                    & "a4"
                    & Tab
                    & "error"
                    & Tab
                    & "o"
                    & Tab
                    & "k"
                    & Tab
                    & "x"
                 and then Clean
                          /= Ada.Strings.Fixed.Translate
                               (Header,
                                Ada.Strings.Maps.To_Mapping
                                  ("|", String'(1 => Tab)))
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
           and then R.Args (1) = R.Args (2)
           and then R.Args (3) = (Finite, 0.0)
           and then R.Args (4) = (Finite, 30.0)
         then
            R.Error_Text := To_Unbounded_String ("-");
         end if;
         if R.Function_Name = Function_Name then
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
      Read (Path, Visit'Access);
      if Report.Rows = 0 then
         Fail (1, "no rows for " & Function_Name);
      end if;
   end Replay;
end Fixture_Support;
