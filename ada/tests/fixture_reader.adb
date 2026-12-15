with Ada.Characters.Handling;
with Ada.Characters.Latin_1;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with Interfaces;

package body Fixture_Reader is

   use type Ada.Containers.Count_Type;

   Tab : constant Character := Ada.Characters.Latin_1.HT;

   type Bits is new Interfaces.Unsigned_64;
   function To_Real is new Ada.Unchecked_Conversion (Bits, Long_Float);

   function Image (N : Natural) return String
   is (Ada.Strings.Fixed.Trim (Natural'Image (N), Ada.Strings.Left));

   function Split (Line : String) return Field_Vectors.Vector is
      Result : Field_Vectors.Vector;
      First  : Positive := Line'First;
   begin
      for I in Line'Range loop
         if Line (I) = Tab then
            Result.Append (To_Unbounded_String (Line (First .. I - 1)));
            First := I + 1;
         end if;
      end loop;
      Result.Append (To_Unbounded_String (Line (First .. Line'Last)));
      return Result;
   end Split;

   function Failure (Text : String) return Parse_Result
   is (Ok => False, Message => To_Unbounded_String (Text));

   --  Removes a final carriage return.
   function Strip (Raw : String) return String
   is (if Raw'Length > 0 and then Raw (Raw'Last) = Ada.Characters.Latin_1.CR
       then Raw (Raw'First .. Raw'Last - 1)
       else Raw);

   --  Adds one line to the table; a message when the line is wrong.
   procedure Add_Line
     (Name    : String;
      Line    : String;
      Line_No : Positive;
      Result  : in out Table;
      Header  : in out Boolean;
      Message : in out Unbounded_String) is
   begin
      if Line'Length > 0 and then Line (Line'First) = '#' then
         null;
      elsif not Header then
         if Line = "" then
            Message :=
              To_Unbounded_String ("fixture " & Name & ": empty header");
         else
            Result.Columns := Split (Line);
            Header := True;
         end if;
      else
         declare
            Fields : constant Field_Vectors.Vector := Split (Line);
         begin
            if Fields.Length = Result.Columns.Length then
               Result.Rows.Append (Fields);
            else
               Message :=
                 To_Unbounded_String
                   ("fixture " & Name & " line " & Image (Line_No)
                    & ": got " & Image (Natural (Fields.Length))
                    & " fields, want "
                    & Image (Natural (Result.Columns.Length)));
            end if;
         end;
      end if;
   end Add_Line;

   function Parse (Name : String; Content : String) return Parse_Result is
      Result  : Table;
      Header  : Boolean := False;
      Message : Unbounded_String;
      Start   : Positive := Content'First;
      Line_No : Natural := 0;
      Last    : constant Integer :=
        (if Content'Length > 0 and then Content (Content'Last) = ASCII.LF
         then Content'Last - 1
         else Content'Last);
   begin
      if Content'Length > 0 then
         for I in Content'First .. Last + 1 loop
            if I = Last + 1 or else Content (I) = ASCII.LF then
               Line_No := Line_No + 1;
               Add_Line
                 (Name, Strip (Content (Start .. I - 1)), Line_No,
                  Result, Header, Message);
               if Length (Message) > 0 then
                  return (Ok => False, Message => Message);
               end if;
               Start := I + 1;
            end if;
         end loop;
      end if;
      if not Header then
         return Failure ("fixture " & Name & ": missing header");
      end if;
      return (Ok => True, Data => Result);
   end Parse;

   function Read (Path : String) return Parse_Result is
      File    : Ada.Text_IO.File_Type;
      Content : Unbounded_String;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Append (Content, Ada.Text_IO.Get_Line (File));
         Append (Content, ASCII.LF);
      end loop;
      Ada.Text_IO.Close (File);
      return Parse (Path, To_String (Content));
   exception
      when Ada.Text_IO.Name_Error | Ada.Text_IO.Use_Error =>
         return Failure ("read fixture: cannot open " & Path);
   end Read;

   function Parse_Float (Field : String) return Float_Field is
      Negative : constant Boolean :=
        Field'Length > 0 and then Field (Field'First) = '-';
      Signed   : constant Boolean :=
        Field'Length > 0 and then Field (Field'First) in '-' | '+';
      Lower    : constant String :=
        Ada.Characters.Handling.To_Lower
          (if Signed then Field (Field'First + 1 .. Field'Last) else Field);
      Sign     : constant Bits := (if Negative then 2**63 else 0);
   begin
      if Field = "" or else Field = "-" then
         return (Kind => Absent);
      elsif Lower = "nan" then
         return (Kind => Present, Value => To_Real (16#7FF8_0000_0000_0000#));
      elsif Lower in "inf" | "infinity" then
         return
           (Kind  => Present,
            Value => To_Real (Sign + 16#7FF0_0000_0000_0000#));
      end if;
      return (Kind => Present, Value => Long_Float'Value (Field));
   exception
      when Constraint_Error =>
         return (Kind => Bad);
   end Parse_Float;

end Fixture_Reader;
