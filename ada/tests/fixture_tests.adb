with Ricemath_Dimensional.Flow;
with Ricemath_Dimensional.Forces;
with Ricemath_Dimensional.Heat;
with Ricemath_Dimensional.Mass_Transfer;
with Ada.Characters.Latin_1;
with Ada.Containers;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with Interfaces;
with AUnit.Assertions;
with Fixture_Reader;
with Fixture_Replay;
with Ricemath_Dimensional.Float_Ops;
with Ricemath_Dimensional.Catalog;
with Ricemath_Dimensional.Convection;

package body Fixture_Tests is

   use AUnit.Assertions;
   use Ricemath_Dimensional;
   use Ada.Strings.Unbounded;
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

   --  Check exact helpers on every fixture argument. Check square roots
   --  of normal squares with the tolerance of each value row.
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

   --  Given fixture rows, replay O, X and P for each float type.
   generic
      type Real is digits <>;
   procedure Check_Convection;
   procedure Check_Convection is
      package C is new Ricemath_Dimensional.Convection (Real);
      Selected : Positive := 1;
      function Eval (Args : Fixture_Replay.Float_Array)
        return Fixture_Replay.Outcome is
         A : constant array (Args'Range) of Real :=
           [for X of Args => Real (X)];
         R : constant C.Result := (case Selected is
           when 1 => C.Grashof (A (1), A (2), A (3), A (4), A (5)),
           when 2 => C.Rayleigh (A (1), A (2), A (3), A (4), A (5), A (6)),
           when 3 => C.Richardson (A (1), A (2), A (3), A (4), A (5)),
           when others => C.Eckert (A (1), A (2), A (3)));
      begin
         return (if R.Ok then (Fixture_Replay.Value, Long_Float (R.Value))
           elsif R.Fault.Kind = Invalid_Input then
             (Fixture_Replay.Invalid_Input,
              To_Unbounded_String (Image (R.Fault.Name)))
           else (Kind => Fixture_Replay.No_Value));
      end Eval;
      --  Given signed inputs, preserve signs, scaling and the Ra identity.
      procedure Properties is
         function R (C64 : Long_Float) return Real is (Real (C64));
         G : constant Real := R (1.7);
         L : constant Real := R (0.7);
         Nu : constant Real := R (0.31);
         Alpha : constant Real := R (0.23);
      begin
         for B in -1 .. 1 loop
            for D in -1 .. 1 loop
               declare
                  Beta : constant Real := Real (B) * R (0.13);
                  Dt : constant Real := Real (D) * R (2.3);
                  Gr : constant Real := C.Grashof (G, Beta, Dt, L, Nu).Value;
                  Ra : constant Real :=
                    C.Rayleigh (G, Beta, Dt, L, Nu, Alpha).Value;
                  Ri : constant Real :=
                    C.Richardson (G, Beta, Dt, L, R (2.1)).Value;
               begin
                  Assert (abs (Ra - Gr * (Nu / Alpha)) <=
                    8.0 * Real'Model_Epsilon * abs Ra, "Ra identity");
                  Assert ((Gr > 0.0) = (B * D > 0) and then
                    (Gr < 0.0) = (B * D < 0) and then
                    (Ri > 0.0) = (B * D > 0) and then
                    (Ri < 0.0) = (B * D < 0), "signed buoyancy");
               end;
            end loop;
         end loop;
         Assert (C.Grashof (G, R (0.13), R (2.3), L, Nu).Value * 8.0 =
           C.Grashof (G, R (0.13), R (2.3), L * 2.0, Nu).Value, "cubic l");
         for Zero of Fixture_Replay.Float_Array'[0.0, -0.0] loop
            Assert (C.Eckert (2.0, 3.0, Real (Zero)).Fault =
              Invalid ("dt", "must not be 0"), "signed zero rejected");
         end loop;
      end Properties;
      Data : constant Parse_Result := Read ("../tests/fixtures/" &
        (if Real'Size = 32 then "values_f32.tsv" else "values.tsv"));
      Counts : constant array (1 .. 4, 1 .. 3) of Natural :=
        [[36, 20, 11], [40, 24, 11], [36, 19, 12], [27, 11, 12]];
   begin
      Assert (Data.Ok, "read convection fixtures");
      Properties;
      for I in 1 .. 4 loop
         Selected := I;
         declare
            F : constant String := (case I is when 1 => "grashof",
              when 2 => "rayleigh", when 3 => "richardson",
              when others => "eckert");
            R : constant Fixture_Replay.Report := Fixture_Replay.Replay
              (Data.Data, F, Long_Float (Real'Model_Epsilon),
               Long_Float (Real'Model_Small), Eval'Unrestricted_Access);
         begin
            Assert (R.Rows = Counts (I, 1) and then
              R.Error_Rows = Counts (I, 2) and then R.X_Rows =
              Counts (I, 3) + (if Real'Size = 32 then 4 else 0), "counts");
            Assert (R.Failures = 0, To_String (R.First));
         end;
      end loop;
   end Check_Convection;
   procedure Convection_Long is new Check_Convection (Long_Float);
   procedure Convection_Short is new Check_Convection (Float);
   --  Given flow/force fixtures and Rust properties, both precisions agree.
   generic
      type Real is digits <>;
      type Bits is mod <>;
      with package Ops is new Ricemath_Dimensional.Float_Ops (Real, Bits);
   package Flow_Checks is
      procedure Run;
   end Flow_Checks;
   package body Flow_Checks is
      package F is new Ricemath_Dimensional.Flow (Real);
      package G is new Ricemath_Dimensional.Forces (Real);
      function "+" (S : String) return Text renames To_Text;
      function R (X : Long_Float) return Real is (Real (X));
      Selected : Positive := 1;
      function Outcome (X : F.Result) return Fixture_Replay.Outcome is
        (if X.Ok then (Fixture_Replay.Value, Long_Float (X.Value))
         elsif X.Fault.Kind = Invalid_Input then
           (Fixture_Replay.Invalid_Input,
            To_Unbounded_String (Image (X.Fault.Name)))
         else (Kind => Fixture_Replay.No_Value));
      function Outcome (X : G.Result) return Fixture_Replay.Outcome is
        (if X.Ok then (Fixture_Replay.Value, Long_Float (X.Value))
         elsif X.Fault.Kind = Invalid_Input then
           (Fixture_Replay.Invalid_Input,
            To_Unbounded_String (Image (X.Fault.Name)))
         else (Kind => Fixture_Replay.No_Value));
      function Eval (Args : Fixture_Replay.Float_Array)
        return Fixture_Replay.Outcome is
         B : constant Real := R (Args (1));
         C : constant Real := R (Args (2));
         D : constant Real := (if Args'Length >= 3 then R (Args (3)) else 1.0);
         E : constant Real := (if Args'Length >= 4 then R (Args (4)) else 1.0);
         H : constant Real := (if Args'Length >= 5 then R (Args (5)) else 1.0);
      begin
            return (case Selected is
              when 1 => Outcome (F.Reynolds (B, C, D, E)),
              when 2 => Outcome (F.Reynolds_Kinematic (B, C, D)),
              when 3 => Outcome (F.Mach (B, C)),
              when 4 => Outcome (F.Froude (B, C, D)),
              when 5 => Outcome (F.Euler (B, C, D)),
              when 6 => Outcome (G.Strouhal (B, C, D)),
              when 7 => Outcome (G.Knudsen (B, C)),
              when 8 => Outcome (G.Weber (B, C, D, E)),
              when 9 => Outcome (G.Capillary (B, C, D)),
              when 10 => Outcome (G.Bond (B, C, D, E)),
              when 11 => Outcome (G.Archimedes (B, C, D, E, H)),
              when 12 => Outcome (G.Galilei (B, C, D)),
              when 13 => Outcome (G.Morton (B, C, D, E, H)),
              when 14 => Outcome (G.Ohnesorge (B, C, D, E)),
              when 15 => Outcome (G.Dean (B, C, D, E, H)),
              when 16 => Outcome (G.Rossby (B, C, D)),
              when 17 => Outcome (G.Ekman (B, C, D)),
              when 18 => Outcome (G.Cauchy (B, C, D)),
              when 19 => Outcome (G.Stokes_Number (B, C, D)),
              when others => Outcome (G.Hartmann (B, C, D, E)));
      end Eval;
      function Value (I : Positive; A : Fixture_Replay.Float_Array)
        return Real is
      begin
         Selected := I;
         return Real (Eval (A).Result);
      end Value;
      procedure Equal (I : Positive; A : Fixture_Replay.Float_Array;
                       Expected : Real) is
      begin
         Assert (Ops.To_Bits (Value (I, A)) = Ops.To_Bits (Expected),
                 "exact property " & I'Image);
      end Equal;
      procedure Properties is
         A : constant Real := Value (1, [998.2, 1.5, 0.05, 1.002E-3]);
         B : constant Real := Value
           (2, [1.5, 0.05, Long_Float (R (1.002E-3) / R (998.2))]);
         Fr : constant Real := Value (4, [2.0, 9.80665, 0.5]);
         Bo : constant Real := Value (10, [1.2, 3.0, 0.7, 0.9]);
         Ro : constant Real := Value (16, [1.3, 0.7, 2.1]);
      begin
         Assert (abs (A - B) <= 8.0 * Real'Model_Epsilon * abs A, "Re");
         Assert (abs (Fr * Fr - 4.0 / (R (9.80665) * R (0.5)))
                 <= 8.0 * Real'Model_Epsilon * Fr * Fr, "Fr square");
         Equal (1, [1.2, 6.0, 0.7, 1.8E-5],
                2.0 * Value (1, [1.2, 3.0, 0.7, 1.8E-5]));
         Equal (5, [150.0, 1.2, 6.0],
                0.25 * Value (5, [150.0, 1.2, 3.0]));
         Equal (3, [170.0, 340.0], 0.5);
         Equal (5, [-8.0, 2.0, 2.0], -1.0);
         Equal (5, [-0.0, 1.0, 2.0], -0.0);
         Equal (6, [3.0, 1.4, 1.3], 2.0 * Value (6, [3.0, 0.7, 1.3]));
         Equal (7, [0.3, 1.4], 0.5 * Value (7, [0.3, 0.7]));
         Equal (8, [1.2, 3.0, 1.4, 0.9],
                2.0 * Value (8, [1.2, 3.0, 0.7, 0.9]));
         Equal (10, [1.2, 3.0, 1.4, 0.9], 4.0 * Bo);
         Equal (10, [-1.2, 3.0, 0.7, 0.9], -Bo);
         Assert (Bo > 0.0, "Bond sign");
         Equal (12, [1.0, 4.0, 1.0], 64.0);
         Assert (Value (11, [1.0, -1.0, 1.0, 1.0, 1.0]) < 0.0
                 and then Value (13, [1.0, 1.0, -1.0, 1.0, 1.0]) < 0.0,
                 "density sign");
         Equal (20, [1.0, 2.0, 1.0, 1.0], 2.0);
         Equal (20, [1.0, 1.0, 4.0, 1.0], 2.0);
         Assert (abs (Ro - Value (17,
           [Long_Float (R (1.3) * R (2.1)), 0.7, 2.1]))
           <= R (1.0E-5) * Ro, "Rossby Ekman");
         Equal (16, [2.6, 0.7, 2.1], 2.0 * Ro);
         Equal (17, [0.3, 0.7, 4.2],
                0.25 * Value (17, [0.3, 0.7, 2.1]));
         for I in 1 .. 20 loop
            if I not in 2 | 4 | 7 | 12 then
               declare
                  Args : Fixture_Replay.Float_Array (1 .. 5) :=
                    [others => 1.0];
               begin
                  Args (if I in 1 | 8 | 9 | 11 | 13 | 15 | 18 then 2 else 1)
                    := 0.0;
                  Equal (I, Args, 0.0);
               end;
            end if;
         end loop;
      end Properties;
      procedure Error_Order is
         Nan : constant Real := Ops.Nan;
         Inf : constant Real :=
           Real (Fixture_Reader.Parse_Float ("inf").Value);
         Faults : constant array (1 .. 9) of Error :=
           [F.Reynolds (Nan, -1.0, 0.0, 0.0).Fault,
            F.Reynolds (1.0, -1.0, 0.0, 0.0).Fault,
            F.Reynolds (1.0, 0.0, 0.0, 0.0).Fault,
            F.Reynolds (1.0, 0.0, 1.0, 0.0).Fault,
            F.Reynolds_Kinematic (1.0, 1.0, Inf).Fault,
            F.Mach (1.0, -0.0).Fault, F.Froude (1.0, 1.0, Nan).Fault,
            F.Euler (Inf, 1.0, 1.0).Fault, F.Euler (1.0, 1.0, 0.0).Fault];
         Names : constant array (1 .. 9) of Text :=
           [+"rho", +"v", +"l", +"mu", +"nu", +"c", +"l", +"dp", +"v"];
      begin
         for I in Faults'Range loop
            Assert (Faults (I) = Invalid (Image (Names (I)),
              (if I = 2 then "must be finite and not negative"
               elsif I = 8 then "must be finite"
               else "must be finite and greater than 0")), "error order");
         end loop;
         Assert (F.Reynolds (Real'Last, Real'Last, 1.0, 1.0).Fault =
           No_Value_Error ("the result is not a finite value of the type"),
           "overflow text");
      end Error_Order;
      procedure Replay (Path : String; First, Last : Positive) is
         Data : constant Fixture_Reader.Parse_Result :=
           Fixture_Reader.Read (Path);
         Names : constant array (1 .. 20) of Text :=
           [+"reynolds", +"reynolds_kinematic", +"mach", +"froude", +"euler",
            +"strouhal", +"knudsen", +"weber", +"capillary", +"bond",
            +"archimedes", +"galilei", +"morton", +"ohnesorge", +"dean",
            +"rossby", +"ekman", +"cauchy", +"stokes_number", +"hartmann"];
         Counts : constant array (1 .. 10, 1 .. 3) of Natural :=
           [[33, 16, 17], [25, 12, 13], [20, 7, 13], [28, 11, 13],
            [28, 11, 17], [25, 12, 13], [20, 8, 12], [33, 16, 15],
            [25, 12, 13], [33, 16, 12]];
      begin
         Assert (Data.Ok, "read " & Path);
         for I in First .. Last loop
            Selected := I;
            declare
               Report : constant Fixture_Replay.Report := Fixture_Replay.Replay
                 (Data.Data, Image (Names (I)),
                  Long_Float (Real'Model_Epsilon),
                  Long_Float (Real'Model_Small), Eval'Unrestricted_Access);
               X : constant Natural := (if I > 10 then 2
                 elsif Real'Size = 32 and then I = 10 then 0
                 elsif Real'Size = 32 and then I in 4 | 8 then 17
                 else Counts (I, 3));
            begin
               Assert (Report.Failures = 0, To_String (Report.First));
               Assert (Report.Rows = (if I <= 10 then Counts (I, 1) else 8),
                       "fixture coverage");
               Assert (Report.X_Rows >= X, "route X coverage");
               if I <= 10 then
                  Assert (Report.Error_Rows = Counts (I, 2), "error coverage");
               end if;
            end;
         end loop;
      end Replay;
      Suffix : constant String :=
        (if Real'Size = 32 then "_f32.tsv" else ".tsv");
      procedure Run is
      begin
         Properties;
         Error_Order;
         Replay ("../tests/fixtures/values" & Suffix, 1, 10);
         Replay ("../tests/data/forces2" & Suffix, 11, 15);
         Replay ("../tests/data/forces3" & Suffix, 16, 20);
      end Run;
   end Flow_Checks;
   package Flow_Long is new
     Flow_Checks (Long_Float, Interfaces.Unsigned_64, Long_Ops);
   package Flow_Short is new
     Flow_Checks (Float, Interfaces.Unsigned_32, Float_Ops);
   --  Given heat and mass fixtures, both precisions replay; ports of the
   --  Rust input-order tests.
   generic
      type Real is digits <>;
   package Heat_Mass_Checks is
      procedure Run;
   end Heat_Mass_Checks;
   package body Heat_Mass_Checks is
      package H is new Ricemath_Dimensional.Heat (Real);
      package M is new Ricemath_Dimensional.Mass_Transfer (Real);
      function R (X : Long_Float) return Real is (Real (X));
      Selected : Positive := 1;
      function Outcome (X : H.Result) return Fixture_Replay.Outcome is
        (if X.Ok then (Fixture_Replay.Value, Long_Float (X.Value))
         elsif X.Fault.Kind = Invalid_Input then
           (Fixture_Replay.Invalid_Input,
            To_Unbounded_String (Image (X.Fault.Name)))
         else (Kind => Fixture_Replay.No_Value));
      function Outcome (X : M.Result) return Fixture_Replay.Outcome is
        (if X.Ok then (Fixture_Replay.Value, Long_Float (X.Value))
         elsif X.Fault.Kind = Invalid_Input then
           (Fixture_Replay.Invalid_Input,
            To_Unbounded_String (Image (X.Fault.Name)))
         else (Kind => Fixture_Replay.No_Value));
      function Eval (Args : Fixture_Replay.Float_Array)
        return Fixture_Replay.Outcome is
         B : constant Real := R (Args (1));
         C : constant Real := R (Args (2));
         D : constant Real := (if Args'Length >= 3 then R (Args (3)) else 1.0);
         E : constant Real := (if Args'Length >= 4 then R (Args (4)) else 1.0);
      begin
         return (case Selected is
           when 1 => Outcome (H.Prandtl (B, C, D)),
           when 2 => Outcome (H.Nusselt (B, C, D)),
           when 3 => Outcome (H.Biot (B, C, D)),
           when 4 => Outcome (H.Peclet (B, C, D)),
           when 5 => Outcome (H.Stanton (B, C, D, E)),
           when 6 => Outcome (H.Fourier (B, C, D)),
           when 7 => Outcome (H.Jakob (B, C, D)),
           when 8 => Outcome (H.Stefan (B, C, D)),
           when 9 => Outcome (H.Graetz (B, C, D, E)),
           when 10 => Outcome (H.Boiling (B, C, D)),
           when 11 => Outcome (M.Schmidt (B, C)),
           when 12 => Outcome (M.Sherwood (B, C, D)),
           when 13 => Outcome (M.Lewis (B, C)),
           when 14 => Outcome (M.Mass_Peclet (B, C, D)),
           when 15 => Outcome (M.Damkohler (B, C, D)),
           when 16 => Outcome (M.Thiele_Modulus (B, C, D)),
           when 17 => Outcome (M.Mass_Stanton (B, C)),
           when others => Outcome (M.Mass_Biot (B, C, D)));
      end Eval;
      procedure Replay (Path : String; First, Last : Positive) is
         Data : constant Fixture_Reader.Parse_Result :=
           Fixture_Reader.Read (Path);
         Names : constant array (1 .. 18) of Unbounded_String :=
           [To_Unbounded_String ("prandtl"), To_Unbounded_String ("nusselt"),
            To_Unbounded_String ("biot"), To_Unbounded_String ("peclet"),
            To_Unbounded_String ("stanton"), To_Unbounded_String ("fourier"),
            To_Unbounded_String ("jakob"), To_Unbounded_String ("stefan"),
            To_Unbounded_String ("graetz"), To_Unbounded_String ("boiling"),
            To_Unbounded_String ("schmidt"),
            To_Unbounded_String ("sherwood"), To_Unbounded_String ("lewis"),
            To_Unbounded_String ("mass_peclet"),
            To_Unbounded_String ("damkohler"),
            To_Unbounded_String ("thiele_modulus"),
            To_Unbounded_String ("mass_stanton"),
            To_Unbounded_String ("mass_biot")];
      begin
         Assert (Data.Ok, "read " & Path);
         for I in First .. Last loop
            Selected := I;
            declare
               Report : constant Fixture_Replay.Report :=
                 Fixture_Replay.Replay
                   (Data.Data, To_String (Names (I)),
                    Long_Float (Real'Model_Epsilon),
                    Long_Float (Real'Model_Small), Eval'Unrestricted_Access);
            begin
               Assert (Report.Failures = 0,
                       To_String (Names (I)) & ": "
                       & To_String (Report.First));
               Assert (Report.Rows > 0, "fixture coverage");
            end;
         end loop;
      end Replay;
      function Name_Of (X : H.Result) return String
      is (if X.Ok then "none" else Image (X.Fault.Name));
      function Name_Of (X : M.Result) return String
      is (if X.Ok then "none" else Image (X.Fault.Name));
      procedure Ports is
         Nan : constant Real :=
           Real (Fixture_Reader.Parse_Float ("nan").Value);
         Z   : constant Real := 0.0;
      begin
         --  Port of tests/mass.rs: the first argument error wins, even at 0.
         Assert (Name_Of (M.Schmidt (Nan, Z)) = "nu", "schmidt nu");
         Assert (Name_Of (M.Schmidt (1.0, -0.0)) = "d", "schmidt d");
         Assert (Name_Of (M.Lewis (1.0, Z)) = "d", "lewis d");
         Assert (Name_Of (M.Sherwood (-1.0, Z, Z)) = "hm", "sherwood hm");
         Assert (Name_Of (M.Sherwood (Z, Z, Z)) = "l", "sherwood l");
         Assert (Name_Of (M.Sherwood (Z, 1.0, Z)) = "d", "sherwood d");
         Assert (Name_Of (M.Mass_Peclet (-1.0, Z, Z)) = "v", "mass_peclet v");
         Assert (Name_Of (H.Nusselt (-1.0, Z, Z)) = "h", "nusselt h");
         Assert (Name_Of (H.Jakob (1.0, Nan, Z)) = "dt", "jakob dt");
         Assert (Name_Of (H.Boiling (-0.0, 1.0, Z)) = "h_fg", "boiling h_fg");
         Assert (M.Sherwood (-0.0, 1.0, 1.0).Ok
                 and then M.Sherwood (-0.0, 1.0, 1.0).Value = 0.0, "zero");
      end Ports;
      procedure Run is
         Suffix : constant String :=
           (if Real'Size = 32 then "_f32.tsv" else ".tsv");
      begin
         Ports;
         Replay ("../tests/fixtures/values" & Suffix, 1, 6);
         Replay ("../tests/data/heat2" & Suffix, 7, 10);
         Replay ("../tests/fixtures/values" & Suffix, 11, 14);
         Replay ("../tests/data/mass2" & Suffix, 15, 18);
      end Run;
   end Heat_Mass_Checks;
   package Heat_Mass_Long is new Heat_Mass_Checks (Long_Float);
   package Heat_Mass_Short is new Heat_Mass_Checks (Float);
   procedure Test_Ports (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check_Long ("../tests/fixtures/values.tsv");
      Check_Short ("../tests/fixtures/values_f32.tsv");
      Convection_Long;
      Convection_Short;
      Flow_Long.Run;
      Flow_Short.Run;
      Heat_Mass_Long.Run;
      Heat_Mass_Short.Run;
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

   function Int_Text (N : Integer) return String is
      S : constant String := Integer'Image (N);
   begin
      return (if N >= 0 then S (2 .. S'Last) else S);
   end Int_Text;
   function Catalog_Text (N : Ricemath_Dimensional.Number) return String is
      package C renames Ricemath_Dimensional.Catalog;
      S : Unbounded_String := To_Unbounded_String (Image (N.Symbol) & "|" &
        Image (N.Name) & "|" & Image (N.Function_Name) & "|" &
        Image (N.Definition) & "|" & Int_Text (N.Denominator) & "|");
      Sum : array (1 .. 7) of Integer := [others => 0];
   begin
      Assert (C.Find (Image (N.Symbol)).Value.all = N, "lookup entry");
      for I in 1 .. N.Factor_Count loop
         declare
            F : constant Factor := N.Factors (I);
            D : constant array (1 .. 7) of Integer :=
              [F.Dim.M, F.Dim.L, F.Dim.T, F.Dim.I,
               F.Dim.Theta, F.Dim.N, F.Dim.J];
         begin
            Assert ((for all J in 1 .. I - 1 => F.Name /= N.Factors (J).Name),
              "unique factors");
            Append (S, (if I = 1 then "" else ";") &
              Image (F.Name) & ":" & Int_Text (F.Exponent) & ":");
            for J in D'Range loop
               Sum (J) := Sum (J) + F.Exponent * D (J);
               Append (S, (if J = 1 then "" else ",") & Int_Text (D (J)));
            end loop;
         end;
      end loop;
      Assert ((for all X of Sum => X = 0), "dimensionless product");
      return To_String (S);
   end Catalog_Text;
   --  Given exact fixture rows, lookup and metadata match every field.
   procedure Test_Catalog (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package C renames Ricemath_Dimensional.Catalog;
      Data : constant Parse_Result := Read ("../tests/fixtures/exact.tsv");
      Rows, Errors : Natural := 0;
   begin
      Assert (Data.Ok and then C.Catalog'Length = 23, "catalog fixtures");
      Assert (C.Find ("Fr").Value.Denominator = 2, "Froude denominator");
      for Row of Data.Data.Rows loop
         declare
            F : constant String := To_String (Row (1));
            A : constant String := To_String (Row (2));
         begin
            if F = "catalog" then
               Rows := Rows + 1;
               Assert (Catalog_Text (C.Catalog (Integer'Value (A) + 1)) =
                 To_String (Row (4)), "catalog " & A);
            elsif F = "find" then
               Rows := Rows + 1;
               declare
                  R : constant C.Result := C.Find (A);
               begin
                  if To_String (Row (3)) = "-" then
                     Assert (R.Ok and then Image (R.Value.Function_Name) =
                       To_String (Row (4)), "find " & A);
                  else
                     Errors := Errors + 1;
                     Assert (not R.Ok and then R.Fault = Invalid
                       ("symbol", "must be a known catalog symbol"),
                       "find error");
                  end if;
               end;
            end if;
         end;
      end loop;
      Assert (Rows = 52 and then Errors = 6, "catalog replay counts");
   end Test_Catalog;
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
         "Float helpers, flow, forces and convection replay");
      Register_Routine
        (T, Test_Catalog'Unrestricted_Access, "Catalog fixture replay");
      Register_Routine
        (T, Test_Edges'Unrestricted_Access, "libm ports on the edge values");
   end Register_Tests;
end Fixture_Tests;
