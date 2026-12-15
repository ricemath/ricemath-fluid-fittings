with Ada.Containers.Indefinite_Vectors;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Test_Caller;
with Guide;

package body Doc_Tests
  with SPARK_Mode => Off
is
   --  Tests read docs/ada.md and the sources, and use host text I/O.
   use AUnit.Assertions;

   Page          : constant String := "docs/ada.md";
   Code_Marker   : constant String :=
     "<!-- source of ada/examples/guide.adb -->";
   Output_Marker : constant String :=
     "<!-- expected output of ada/examples/guide.adb -->";

   package Lines is new Ada.Containers.Indefinite_Vectors (Positive, String);

   function Read (Path : String) return Lines.Vector;

   function Read (Path : String) return Lines.Vector is
      File   : Ada.Text_IO.File_Type;
      Result : Lines.Vector;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Result.Append (Ada.Text_IO.Get_Line (File));
      end loop;
      Ada.Text_IO.Close (File);
      return Result;
   end Read;

   --  Block gives the lines of the fenced block that follows Marker.
   --  First is the page line of its first line.
   procedure Block
     (Doc    : Lines.Vector;
      Marker : String;
      Found  : out Lines.Vector;
      First  : out Positive);

   procedure Block
     (Doc    : Lines.Vector;
      Marker : String;
      Found  : out Lines.Vector;
      First  : out Positive)
   is
      Index : Positive := 1;
   begin
      Found.Clear;
      First := 1;
      while Index <= Natural (Doc.Length) and then Doc (Index) /= Marker loop
         Index := Index + 1;
      end loop;
      Assert (Index < Natural (Doc.Length), Page & " has no " & Marker);
      Index := Index + 1;
      declare
         Fence : constant String := Doc (Index);
      begin
         Assert
           (Fence'Length >= 3
            and then Fence (Fence'First .. Fence'First + 2) = "```",
            Page & ": no fence after marker");
      end;
      First := Index + 1;
      Index := Index + 1;
      while Index <= Natural (Doc.Length) and then Doc (Index) /= "```" loop
         Found.Append (Doc (Index));
         Index := Index + 1;
      end loop;
   end Block;

   --  Same names the first page line that differs from the expected text.
   procedure Same
     (Doc : Lines.Vector; First : Positive; Expected : Lines.Vector);

   procedure Same
     (Doc : Lines.Vector; First : Positive; Expected : Lines.Vector) is
   begin
      for Offset in 1 .. Natural (Expected.Length) loop
         declare
            Number : constant Positive := First + Offset - 1;
         begin
            Assert
              (Number <= Natural (Doc.Length)
               and then Doc (Number) = Expected (Offset),
               Page
               & " line"
               & Number'Image
               & " differs from the example: "
               & Expected (Offset));
         end;
      end loop;
      --  The page block must end where the example ends.
      Assert
        (First + Natural (Expected.Length) > Natural (Doc.Length)
         or else Doc (First + Natural (Expected.Length)) = "```",
         Page
         & " line"
         & Positive'Image (First + Natural (Expected.Length))
         & " holds more than the example");
   end Same;

   function Split (Text : String) return Lines.Vector;

   function Split (Text : String) return Lines.Vector is
      Result : Lines.Vector;
      Start  : Positive := Text'First;
   begin
      for Index in Text'Range loop
         if Text (Index) = ASCII.LF then
            Result.Append (Text (Start .. Index - 1));
            Start := Index + 1;
         end if;
      end loop;
      Result.Append (Text (Start .. Text'Last));
      return Result;
   end Split;

   --  Given the example source, the page shows the same code.
   procedure Example_Code (T : in out Test) is
      pragma Unreferenced (T);
      Doc   : constant Lines.Vector := Read (Page);
      Found : Lines.Vector;
      First : Positive;
   begin
      Block (Doc, Code_Marker, Found, First);
      Same (Doc, First, Read ("ada/examples/guide.adb"));
   end Example_Code;

   --  Given the example program, the page shows its output.
   procedure Example_Output (T : in out Test) is
      pragma Unreferenced (T);
      Doc   : constant Lines.Vector := Read (Page);
      Found : Lines.Vector;
      First : Positive;
   begin
      Block (Doc, Output_Marker, Found, First);
      Same (Doc, First, Split (Guide.Output));
   end Example_Output;

   Modules : constant String :=
     "basis bend contraction diffuser entrance expansion flow nozzle"
     & " orifice_plate valve ";

   function Has_Heading (Doc : Lines.Vector; Name : String) return Boolean;

   function Has_Heading (Doc : Lines.Vector; Name : String) return Boolean is
   begin
      for Line of Doc loop
         if Line = "### " & Name then
            return True;
         end if;
      end loop;
      return False;
   end Has_Heading;

   procedure Check_Module
     (Doc : Lines.Vector; Module : String; Count : in out Natural);

   procedure Check_Module
     (Doc : Lines.Vector; Module : String; Count : in out Natural) is
   begin
      for Line of Read ("ada/src/ricemath_fluid_fittings-" & Module & ".ads")
      loop
         if Line'Length > 12 and then Line (1 .. 12) = "   function " then
            declare
               Rest : constant String := Line (13 .. Line'Last);
               Stop : constant Natural := Ada.Strings.Fixed.Index (Rest, " ");
               Name : constant String :=
                 (if Stop = 0 then Rest else Rest (Rest'First .. Stop - 1));
            begin
               Count := Count + 1;
               Assert
                 (Has_Heading (Doc, Name),
                  Page & " has no ### section for " & Name);
            end;
         end if;
      end loop;
   end Check_Module;

   --  Given each public function of the library, the page names it.
   procedure Every_Function (T : in out Test) is
      pragma Unreferenced (T);
      Doc   : constant Lines.Vector := Read (Page);
      Count : Natural := 0;
      Start : Positive := Modules'First;
   begin
      for Index in Modules'Range loop
         if Modules (Index) = ' ' then
            declare
               Module : constant String := Modules (Start .. Index - 1);
            begin
               Start := Index + 1;
               Check_Module (Doc, Module, Count);
            end;
         end if;
      end loop;
      Assert (Count = 38, "found" & Count'Image & " public functions");
   end Every_Function;

   package Caller is new AUnit.Test_Caller (Test);

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      S.Add_Test
        (Caller.Create ("page holds the example code", Example_Code'Access));
      S.Add_Test
        (Caller.Create
           ("page holds the example output", Example_Output'Access));
      S.Add_Test
        (Caller.Create
           ("page names every public function", Every_Function'Access));
      return S;
   end Suite;
end Doc_Tests;
