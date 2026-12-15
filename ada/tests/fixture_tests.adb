with Ada.Characters.Latin_1;
with Ada.Containers;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with Interfaces;
with AUnit.Assertions;
with Fixture_Reader;
with Fixture_Replay;
with Ricemath_Dimensional.Float_Ops;

package body Fixture_Tests is

   use AUnit.Assertions;
   use Fixture_Reader;
   use type Ada.Containers.Count_Type;

   Tab : constant Character := Ada.Characters.Latin_1.HT;
   LF  : constant Character := Ada.Characters.Latin_1.LF;

   package Float_Ops is new
     Ricemath_Dimensional.Float_Ops (Float, Interfaces.Unsigned_32);
   package Long_Ops is new
     Ricemath_Dimensional.Float_Ops (Long_Float, Interfaces.Unsigned_64);

   overriding
   function Name (T : Case_Type) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Fixture reader, replay and libm ports");
   end Name;

   --  Data rows of a file counted by a second method: lines that do not
   --  start with '#', less the column line.
   function Count_Rows (Path : String) return Natural is
      File  : Ada.Text_IO.File_Type;
      Count : Integer := -1;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length = 0 or else Line (Line'First) /= '#' then
               Count := Count + 1;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return Natural (Count);
   end Count_Rows;

   procedure Test_Row_Counts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Float_Head : constant String :=
        "function"
        & Tab
        & "args"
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
      Exact_Head : constant String :=
        "function" & Tab & "args" & Tab & "error" & Tab & "value" & Tab & "x";
   begin
      for I in 1 .. 3 loop
         declare
            Name   : constant String :=
              (case I is
                 when 1      => "exact.tsv",
                 when 2      => "values.tsv",
                 when others => "values_f32.tsv");
            Path   : constant String := "../tests/fixtures/" & Name;
            Result : constant Parse_Result := Read (Path);
            Head   : Ada.Strings.Unbounded.Unbounded_String;
         begin
            Assert (Result.Ok, Path & ": read failed");
            for C of Result.Data.Columns loop
               if Ada.Strings.Unbounded.Length (Head) > 0 then
                  Ada.Strings.Unbounded.Append (Head, Tab);
               end if;
               Ada.Strings.Unbounded.Append (Head, C);
            end loop;
            Assert
              (Ada.Strings.Unbounded.To_String (Head)
               = (if I = 1 then Exact_Head else Float_Head),
               Path & ": column line");
            Assert
              (Natural (Result.Data.Rows.Length) = Count_Rows (Path),
               Path & ": row count");
            Assert (Result.Data.Rows.Length > 0, Path & ": no rows");
         end;
      end loop;
   end Test_Row_Counts;

   procedure Test_Bad_Row (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Bad : constant Parse_Result :=
        Parse
          ("t.tsv",
           "# c"
           & LF
           & "a"
           & Tab
           & "b"
           & LF
           & "1"
           & Tab
           & "2"
           & LF
           & "3"
           & LF);
      Ok  : constant Parse_Result :=
        Parse
          ("t.tsv",
           "# c"
           & LF
           & "a"
           & Tab
           & "b"
           & Ada.Characters.Latin_1.CR
           & LF
           & "1"
           & Tab
           & ""
           & LF);
   begin
      Assert (not Bad.Ok, "a short row must fail");
      Assert
        (Ada.Strings.Unbounded.To_String (Bad.Message)
         = "fixture t.tsv line 4: got 1 fields, want 2",
         "message names the line");
      Assert (Ok.Ok and then Ok.Data.Rows.Length = 1, "CRLF and empty field");
      Assert (not Parse ("t.tsv", "# only").Ok, "missing header");
      Assert (not Parse ("t.tsv", "").Ok, "empty file");
      Assert (not Read ("../tests/fixtures/none.tsv").Ok, "missing file");
   end Test_Bad_Row;

   procedure Test_Fields (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Nan : constant Float_Field := Parse_Float ("NaN");
      Inf : constant Float_Field := Parse_Float ("-inf");
      Num : constant Float_Field := Parse_Float ("1.5e-05");
   begin
      Assert (Nan.Kind = Present and then Nan.Value /= Nan.Value, "NaN");
      Assert
        (Inf.Kind = Present and then Inf.Value < -Long_Float'Last, "-inf");
      Assert (Parse_Float ("inf").Value > Long_Float'Last, "inf");
      Assert (Parse_Float ("").Kind = Absent, "empty field");
      Assert (Parse_Float ("-").Kind = Absent, "dash");
      Assert (Parse_Float ("abc").Kind = Bad, "text");
      Assert
        (Num.Kind = Present and then abs (Num.Value - 1.5E-5) < 1.0E-18,
         "number");
   end Test_Fields;

   procedure Test_Replay_Rules (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Fixture_Replay;
      Zero : constant Long_Float := 0.0;
      Nan  : constant Long_Float := Parse_Float ("nan").Value;
      Data : constant Parse_Result := Read ("../tests/fixtures/values.tsv");
   begin
      Assert (Route_O (1.0, 1.0, Zero), "equal values");
      Assert (Route_O (1.0, 1.5, 0.5), "inside the bound");
      Assert (not Route_O (1.0, 1.5, 0.25), "outside the bound");
      Assert (not Route_O (Nan, Nan, 1.0), "NaN never passes");
      Assert (Route_X (1.0, 2.0, 1.5, 0.5), "route X widens by abs (x - o)");
      Assert (not Route_X (1.0, 3.0, 3.0, 0.5), "route X outside");
      declare
         R : constant Report :=
           Replay (Data.Data, "no_such_function", 1.0, 1.0, null);
      begin
         Assert (R.Rows = 0 and then R.Failures = 0, "no rows");
      end;
   end Test_Replay_Rules;

   --  The ports against the values of the fixture files: the exact helpers
   --  and the correctly rounded square root, on every float argument.
   generic
      type Real is digits <>;
      type Bits is mod <>;
      with package Ops is new Ricemath_Dimensional.Float_Ops (Real, Bits);
   procedure Check_Ports (Path : String);

   procedure Check_Ports (Path : String) is
      Result  : constant Parse_Result := Read (Path);
      Checked : Natural := 0;

      procedure Check (V : Real; K : Float_Field) is
         F : constant Ops.Frexp_Result := Ops.Frexp (V);
      begin
         if V /= V or else not Ops.Is_Finite (V) then
            return;
         end if;
         Checked := Checked + 1;
         Assert (Ops.Ldexp (F.Mantissa, F.Exponent) = V, "ldexp (frexp)");
         Assert
           (V = 0.0
            or else (abs F.Mantissa >= 0.5 and then abs F.Mantissa < 1.0),
            "mantissa range");
         Assert
           (Ops.To_Bits (Ops.Abs_Value (V)) = Ops.To_Bits (abs V), "abs bits");
         Assert (Ops.Ldexp (V, 0) = V, "ldexp zero");
         Assert
           (Ops.Ldexp (Ops.Ldexp (V, -3), 3) = V
            or else abs V < Ops.Min_Positive * 16.0,
            "scale back");
         if K.Kind = Present
           and then abs V < Real'Last / abs V
           and then abs V > Ops.Sqrt (Ops.Min_Positive)
         then
            Assert
              (abs (Ops.Sqrt (V * V) - abs V)
               <= Real (K.Value) * (Ops.Epsilon * abs V + Ops.Min_Positive),
               "sqrt of a normal square within the row tolerance");
         end if;
      end Check;
   begin
      Assert (Result.Ok, Path & ": read failed");
      for Row of Result.Data.Rows loop
         declare
            Text  : constant String :=
              Ada.Strings.Unbounded.To_String (Row (2));
            First : Positive := Text'First;
         begin
            for I in Text'First .. Text'Last + 1 loop
               if I = Text'Last + 1 or else Text (I) = ',' then
                  declare
                     F : constant Float_Field :=
                       Parse_Float (Text (First .. I - 1));
                  begin
                     if F.Kind = Present then
                        Check
                          (Ops.From_F64 (F.Value),
                           Parse_Float
                             (Ada.Strings.Unbounded.To_String (Row (6))));
                     end if;
                  end;
                  First := I + 1;
               end if;
            end loop;
         end;
      end loop;
      Assert (Checked > 0, Path & ": no values checked");
   end Check_Ports;

   procedure Check_Long is new
     Check_Ports (Long_Float, Interfaces.Unsigned_64, Long_Ops);
   procedure Check_Short is new
     Check_Ports (Float, Interfaces.Unsigned_32, Float_Ops);

   procedure Test_Ports (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check_Long ("../tests/fixtures/values.tsv");
      Check_Short ("../tests/fixtures/values_f32.tsv");
   end Test_Ports;

   --  The edge cases of the libm functions, from the attributes of the type.
   generic
      type Real is digits <>;
      type Bits is mod <>;
      with package Ops is new Ricemath_Dimensional.Float_Ops (Real, Bits);
   procedure Check_Edges;

   procedure Check_Edges is
      Tiny : constant Real := Real'Succ (0.0);
      Big  : constant Real := Real'Last;
      Sub  : constant Ops.Frexp_Result := Ops.Frexp (Tiny);
   begin
      Assert (Ops.Epsilon = Real'Succ (1.0) - 1.0, "epsilon");
      Assert (Ops.Min_Positive = Real'Model_Small, "min positive");
      Assert
        (Sub.Mantissa = 0.5
         and then Sub.Exponent = Real'Machine_Emin - Real'Machine_Mantissa + 1,
         "frexp of the smallest subnormal");
      Assert (Ops.Ldexp (Sub.Mantissa, Sub.Exponent) = Tiny, "subnormal back");
      Assert (Ops.Ldexp (Big, 1) > Big, "overflow gives infinity");
      Assert (Ops.Ldexp (Tiny, -1) = 0.0, "underflow gives 0");
      Assert
        (Ops.Ldexp (Tiny, 3 * Real'Machine_Emax) = Big
         or else Ops.Ldexp (Tiny, 3 * Real'Machine_Emax) > Big,
         "large scale");
      Assert (Ops.Ldexp (Big, 3 * Real'Machine_Emin) = 0.0, "tiny scale");
      Assert (Ops.Frexp (0.0).Exponent = 0, "frexp 0");
      Assert (Ops.Frexp (Ops.Nan).Exponent = 0, "frexp NaN");
      Assert (Ops.Is_Nan (Ops.Sqrt (-1.0)), "sqrt of a negative value");
      Assert
        (Ops.Sqrt (0.0) = 0.0 and then Ops.Sqrt (4.0) = 2.0, "sqrt exact");
      Assert
        (Ops.Sqrt (Ops.Ldexp (1.0, 1)) * Ops.Sqrt (Ops.Ldexp (1.0, 1)) /= 0.0,
         "sqrt two");
      Assert (Ops.Mantissa_Digits = Real'Machine_Mantissa, "digits");
   end Check_Edges;

   procedure Edges_Long is new
     Check_Edges (Long_Float, Interfaces.Unsigned_64, Long_Ops);
   procedure Edges_Short is new
     Check_Edges (Float, Interfaces.Unsigned_32, Float_Ops);

   procedure Test_Edges (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Edges_Long;
      Edges_Short;
   end Test_Edges;

   overriding
   procedure Register_Tests (T : in out Case_Type) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine
        (T,
         Test_Row_Counts'Unrestricted_Access,
         "Row counts of the fixture files");
      Register_Routine
        (T, Test_Bad_Row'Unrestricted_Access, "A bad row names the line");
      Register_Routine
        (T,
         Test_Fields'Unrestricted_Access,
         "NaN, infinities and empty fields");
      Register_Routine
        (T, Test_Replay_Rules'Unrestricted_Access, "Replay comparison rules");
      Register_Routine
        (T,
         Test_Ports'Unrestricted_Access,
         "libm ports on the fixture values");
      Register_Routine
        (T, Test_Edges'Unrestricted_Access, "libm ports on the edge values");
   end Register_Tests;

end Fixture_Tests;
