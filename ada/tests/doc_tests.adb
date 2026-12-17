with Ada.Containers.Vectors;
with Ada.Directories;
with Ada.Environment_Variables;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;
with Doc_Example;

package body Doc_Tests is

   use AUnit.Assertions;
   use Ada.Strings.Unbounded;

   Page    : constant String := "../docs/ada.md";
   Program : constant String := "../examples/doc_example.adb";

   package Line_Vectors is new
     Ada.Containers.Vectors (Positive, Unbounded_String);

   function Read_Lines (Path : String) return Line_Vectors.Vector is
      File   : Ada.Text_IO.File_Type;
      Result : Line_Vectors.Vector;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Result.Append (To_Unbounded_String (Ada.Text_IO.Get_Line (File)));
      end loop;
      Ada.Text_IO.Close (File);
      return Result;
   end Read_Lines;

   function Starts (Line, Prefix : String) return Boolean
   is (Line'Length >= Prefix'Length
       and then Line (Line'First .. Line'First + Prefix'Length - 1) = Prefix);

   --  The lines of the fenced block that follows the marker line Marker.
   function Page_Block
     (Lines : Line_Vectors.Vector; Marker : String) return Line_Vectors.Vector
   is
      Result : Line_Vectors.Vector;
      Found  : Boolean := False;
      Inside : Boolean := False;
   begin
      for Line of Lines loop
         declare
            Text : constant String := To_String (Line);
         begin
            if Inside then
               exit when Starts (Text, "```");
               Result.Append (Line);
            elsif Found and then Starts (Text, "```") then
               Inside := True;
            elsif Text = Marker then
               Found := True;
            end if;
         end;
      end loop;
      return Result;
   end Page_Block;

   --  The statements between the doc markers of the program, without the
   --  six spaces of indent.
   function Program_Block
     (Lines : Line_Vectors.Vector) return Line_Vectors.Vector
   is
      Result : Line_Vectors.Vector;
      Inside : Boolean := False;
   begin
      for Line of Lines loop
         declare
            Text : constant String := To_String (Line);
            Trim : constant String :=
              Ada.Strings.Fixed.Trim (Text, Ada.Strings.Both);
         begin
            if Trim = "--  doc-begin" then
               Inside := True;
            elsif Trim = "--  doc-end" then
               Inside := False;
            elsif Inside then
               Result.Append
                 (To_Unbounded_String (Text (Text'First + 6 .. Text'Last)));
            end if;
         end;
      end loop;
      return Result;
   end Program_Block;

   procedure Compare
     (Want, Got : Line_Vectors.Vector; What : String) is
   begin
      for I in 1 .. Natural'Max (Natural (Want.Length), Natural (Got.Length))
      loop
         declare
            W : constant String :=
              (if I <= Natural (Want.Length)
               then To_String (Want (I))
               else "(no line)");
            G : constant String :=
              (if I <= Natural (Got.Length)
               then To_String (Got (I))
               else "(no line)");
         begin
            Assert
              (W = G,
               What & " line" & I'Image & " differs: page has '" & W
               & "', program has '" & G & "'");
         end;
      end loop;
   end Compare;

   procedure Test_Example_Code (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Compare
        (Page_Block
           (Read_Lines (Page),
            "<!-- example code of ada/examples/doc_example.adb -->"),
         Program_Block (Read_Lines (Program)),
         "example code");
   end Test_Example_Code;

   procedure Test_Example_Output (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Root : constant String :=
        (if Ada.Environment_Variables.Exists ("RICEMATH_ADA_OBJ")
         then Ada.Environment_Variables.Value ("RICEMATH_ADA_OBJ")
         else "obj");
      Path : constant String := Root & "/doc_example.out";
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, Path);
      Ada.Text_IO.Set_Output (File);
      Doc_Example.Run;
      Ada.Text_IO.Set_Output (Ada.Text_IO.Standard_Output);
      Ada.Text_IO.Close (File);
      Compare
        (Page_Block
           (Read_Lines (Page),
            "<!-- expected output of ada/examples/doc_example.adb -->"),
         Read_Lines (Path),
         "example output");
      Ada.Directories.Delete_File (Path);
   end Test_Example_Output;

   function Has_Section (Lines : Line_Vectors.Vector; Name : String)
     return Boolean is
   begin
      for Line of Lines loop
         declare
            Text : constant String := To_String (Line);
         begin
            if Text = "### " & Name
              or else Starts (Text, "### ") and then
                Ada.Strings.Fixed.Index (Text, "(" & Name & ")") > 0
            then
               return True;
            end if;
         end;
      end loop;
      return False;
   end Has_Section;

   --  Checks the heading and the four fields of one section.
   procedure Check_Name (Lines : Line_Vectors.Vector; Name : String) is
   begin
      Assert (Has_Section (Lines, Name), "docs/ada.md has no section " & Name);
   end Check_Name;

   --  The named numbers are found in the specification files.
   procedure Check_Package
     (Lines : Line_Vectors.Vector; Spec : String)
   is
      Specs : constant Line_Vectors.Vector := Read_Lines (Spec);
      Count : Natural := 0;
   begin
      for Line of Specs loop
         declare
            Text : constant String := To_String (Line);
            Stop : constant Natural := Ada.Strings.Fixed.Index (Text, " (");
         begin
            if Starts (Text, "   function ")
              and then Stop > 0
              and then Ada.Strings.Fixed.Index (Text, ": Real) return") > 0
            then
               Check_Name (Lines, Text (Text'First + 12 .. Stop - 1));
               Count := Count + 1;
            end if;
         end;
      end loop;
      Assert (Count > 0, "no function found in " & Spec);
   end Check_Package;

   procedure Test_Every_Function (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Lines : constant Line_Vectors.Vector := Read_Lines (Page);
      Src   : constant String := "src/ricemath_dimensional-";
   begin
      for Part of
        [To_Unbounded_String ("flow"),
         To_Unbounded_String ("forces"),
         To_Unbounded_String ("heat"),
         To_Unbounded_String ("mass_transfer"),
         To_Unbounded_String ("convection")]
      loop
         Check_Package (Lines, Src & To_String (Part) & ".ads");
      end loop;
      for Name of
        [To_Unbounded_String ("Rank"),
         To_Unbounded_String ("Product_Dimension"),
         To_Unbounded_String ("Nullspace_Basis"),
         To_Unbounded_String ("Default_Repeating"),
         To_Unbounded_String ("Repeating_By_Preference"),
         To_Unbounded_String ("Is_Repeating_Set"),
         To_Unbounded_String ("Pi_Groups"),
         To_Unbounded_String ("Format_Dimension"),
         To_Unbounded_String ("Parse_Dimension"),
         To_Unbounded_String ("Catalog"),
         To_Unbounded_String ("Find"),
         To_Unbounded_String ("Make_Echelon"),
         To_Unbounded_String ("Variables"),
         To_Unbounded_String ("Pivots"),
         To_Unbounded_String ("Entry_At")]
      loop
         Check_Name (Lines, To_String (Name));
      end loop;
   end Test_Every_Function;

   overriding
   function Name (T : Case_Type) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ricemath_Dimensional docs/ada.md");
   end Name;

   overriding
   procedure Register_Tests (T : in out Case_Type) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine
        (T, Test_Example_Code'Access, "example code equals the page");
      Register_Routine
        (T, Test_Example_Output'Access, "example output equals the page");
      Register_Routine
        (T, Test_Every_Function'Access, "every function is in the page");
   end Register_Tests;

end Doc_Tests;
