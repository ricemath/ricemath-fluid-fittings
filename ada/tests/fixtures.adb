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

   function Split (Line : String) return Fields.Vector;
   function Split (Line : String) return Fields.Vector is
      Result : Fields.Vector;
      First  : Positive := Line'First;
   begin
      for I in Line'Range loop
         if Line (I) = ASCII.HT then
            Result.Append (Line (First .. I - 1));
            First := I + 1;
         end if;
      end loop;
      Result.Append (Line (First .. Line'Last));
      return Result;
   end Split;

   procedure Add_Line (Data : in out Table; Text : String; Line : Positive);
   procedure Add_Line (Data : in out Table; Text : String; Line : Positive) is
      Last : Natural := Text'Last;
   begin
      if Last >= Text'First and then Text (Last) = ASCII.CR then
         Last := Last - 1;
      end if;
      if Last >= Text'First and then Text (Text'First) = '#' then
         return;
      end if;
      declare
         Values : constant Fields.Vector := Split (Text (Text'First .. Last));
      begin
         if Data.Columns.Is_Empty then
            Data.Columns := Values;
         elsif Values.Length /= Data.Columns.Length then
            raise Fixture_Error
              with "line" & Positive'Image (Line) & ": inconsistent row width";
         else
            Data.Rows.Append (Row'(Line, Values));
         end if;
      end;
   end Add_Line;

   function Parse (Text : String) return Table is
      Data  : Table;
      First : Positive := Text'First;
      Line  : Positive := 1;
   begin
      for I in Text'Range loop
         if Text (I) = ASCII.LF then
            Add_Line (Data, Text (First .. I - 1), Line);
            First := I + 1;
            Line := Line + 1;
         end if;
      end loop;
      if First <= Text'Last then
         Add_Line (Data, Text (First .. Text'Last), Line);
      end if;
      if Data.Columns.Is_Empty then
         raise Fixture_Error
           with "line" & Positive'Image (Line) & ": missing column header";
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

   function Column (Data : Table; Name : String) return Natural is
   begin
      for I in Data.Columns.First_Index .. Data.Columns.Last_Index loop
         if Data.Columns (I) = Name then
            return I;
         end if;
      end loop;
      return 0;
   end Column;
end Fixtures;
