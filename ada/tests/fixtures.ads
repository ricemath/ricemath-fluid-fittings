with Ada.Containers.Indefinite_Vectors;
with Ada.Containers.Vectors;

--  Test-only reader. It keeps empty fields and reports physical line numbers.

package Fixtures
  with SPARK_Mode => Off
is
   --  Text parsing and IEEE special values are outside SPARK.
   package Fields is new Ada.Containers.Indefinite_Vectors (Positive, String);
   type Row is record
      Line   : Positive;
      Values : Fields.Vector;
   end record;
   package Row_Vectors is new Ada.Containers.Vectors (Positive, Row);
   type Table is record
      Columns : Fields.Vector;
      Rows    : Row_Vectors.Vector;
   end record;
   Fixture_Error : exception;
   function Parse (Text : String) return Table;
   function Read (Path : String) return Table;

   function Number (Text : String) return Long_Float;
   function Is_Finite (Value : Long_Float) return Boolean;
end Fixtures;
