with Ada.Characters.Handling;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with Interfaces;

package body Fixtures is
   use Ada.Strings.Unbounded;
   use type Interfaces.Unsigned_64;
   use type Ada.Containers.Count_Type;
   function Bits is new
     Ada.Unchecked_Conversion (Long_Float, Interfaces.Unsigned_64);
   function Value is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);

   function Is_Finite (Value : Long_Float) return Boolean
   is ((Bits (Value) and 16#7ff0_0000_0000_0000#) /= 16#7ff0_0000_0000_0000#);

   function Number (Text : String) return Optional_Number is
      Lower : constant String := Ada.Characters.Handling.To_Lower (Text);
   begin
      if Lower = "-" then
         return (Present => False);
      elsif Lower = "nan" then
         return (True, Value (16#7ff8_0000_0000_0000#));
      elsif Lower = "inf" or Lower = "+inf" then
         return (True, Value (16#7ff0_0000_0000_0000#));
      elsif Lower = "-inf" then
         return (True, Value (16#fff0_0000_0000_0000#));
      else
         return (True, Long_Float'Value (Text));
      end if;
   exception
      when Constraint_Error =>
         raise Fixture_Error with "bad number: " & Text;
   end Number;

   function Split (Line : String; Separator : Character) return Fields.Vector
   is
      Result : Fields.Vector;
      First  : Positive := Line'First;
   begin
      for I in Line'Range loop
         if Line (I) = Separator then
            Result.Append (Line (First .. I - 1));
            First := I + 1;
         end if;
      end loop;
      Result.Append (Line (First .. Line'Last));
      return Result;
   end Split;

   function Parse (Text : String) return Table is
      Data  : Table;
      Lines : constant Fields.Vector := Split (Text, ASCII.LF);
   begin
      for I in Lines.First_Index .. Lines.Last_Index loop
         declare
            Line   : constant String := Lines (I);
            Last   : constant Natural :=
              Line'Last
              - (if Line'Length > 0 and then Line (Line'Last) = ASCII.CR
                 then 1
                 else 0);
            Values : constant Fields.Vector :=
              Split (Line (Line'First .. Last), ASCII.HT);
         begin
            if (Line'Length > 0 and then Line (Line'First) = '#')
              or else (I = Lines.Last_Index and then Line = "")
            then
               null;
            elsif Data.Columns.Is_Empty then
               Data.Columns := Values;
            elsif Values.Length /= Data.Columns.Length then
               raise Fixture_Error
                 with "line" & Positive'Image (I) & ": inconsistent row width";
            else
               Data.Rows.Append (Row'(I, Values));
            end if;
         end;
      end loop;
      if Data.Columns.Is_Empty then
         raise Fixture_Error
           with
             "line"
             & Positive'Image (Lines.Last_Index)
             & ": missing column header";
      end if;
      return Data;
   end Parse;

   function Read (Path : String) return Table is
      File : Ada.Text_IO.File_Type;
      Text : Unbounded_String;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Append (Text, Ada.Text_IO.Get_Line (File));
         Append (Text, ASCII.LF);
      end loop;
      Ada.Text_IO.Close (File);
      return Parse (To_String (Text));
   exception
      when others =>
         if Ada.Text_IO.Is_Open (File) then
            Ada.Text_IO.Close (File);
         end if;
         raise;
   end Read;

end Fixtures;
