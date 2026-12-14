--  The reader of the .tsv files of tests/fixtures/ (tests/common/mod.rs and
--  go/internal/fixture): comment lines start with '#', the first other line
--  holds the column names, and every data row has the same field count.
--  A failure is a value that names the line, not an exception.

with Ada.Containers.Vectors;
with Ada.Strings.Unbounded;

package Fixture_Reader is

   use Ada.Strings.Unbounded;

   package Field_Vectors is new
     Ada.Containers.Vectors (Positive, Unbounded_String);
   package Row_Vectors is new
     Ada.Containers.Vectors
       (Positive, Field_Vectors.Vector, Field_Vectors."=");

   type Table is record
      Columns : Field_Vectors.Vector;
      Rows    : Row_Vectors.Vector;
   end record;

   type Parse_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Data : Table;

         when False =>
            Message : Unbounded_String;
      end case;
   end record;

   --  Parses the text of a file; Name only appears in the messages.
   function Parse (Name : String; Content : String) return Parse_Result;

   --  Reads a file; a file that cannot be opened gives a message.
   function Read (Path : String) return Parse_Result;

   --  A numeric field: "-" or an empty field is absent, NaN and the
   --  infinities (with or without a sign) are values.
   type Field_Kind is (Absent, Present, Bad);
   type Float_Field (Kind : Field_Kind := Absent) is record
      case Kind is
         when Present =>
            Value : Long_Float;

         when Absent | Bad =>
            null;
      end case;
   end record;

   function Parse_Float (Field : String) return Float_Field;

end Fixture_Reader;
