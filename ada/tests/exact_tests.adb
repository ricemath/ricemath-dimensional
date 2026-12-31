with Ada.Strings.Unbounded;
with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Dimensional.Matrix;
with Ricemath_Dimensional.Notation;
with Ricemath_Dimensional.Nullspace;

package body Exact_Tests is

   use AUnit.Assertions;
   use Ricemath_Dimensional;
   use Ricemath_Dimensional.Matrix;
   use Ada.Strings.Unbounded;
   use type Natural_Results.Result;
   use type Dimension_Results.Result;
   use type Nullspace.Long_Results.Result;

   function Img (N : Long_Long_Integer) return String is
      S : constant String := N'Image;
   begin
      return (if N < 0 then S else S (S'First + 1 .. S'Last));
   end Img;

   --  The comma separated integers of a field.
   function Ints (S : String) return Integer_Array is
      Out_A : Integer_Array (1 .. S'Length + 1);
      N     : Natural := 0;
      From  : Positive := S'First;
   begin
      if S = "-" or else S = "" then
         return Out_A (1 .. 0);
      end if;
      for K in S'First .. S'Last + 1 loop
         if K > S'Last or else S (K) = ',' then
            N := N + 1;
            Out_A (N) := Long_Long_Integer'Value (S (From .. K - 1));
            From := K + 1;
         end if;
      end loop;
      return Out_A (1 .. N);
   end Ints;

   function Vars_Of (A : Integer_Array) return Dimension_Array is
      Vars : Dimension_Array (1 .. Natural (A (A'First)));
      Exps : Exponent_Array;
   begin
      for J in Vars'Range loop
         for I in Exps'Range loop
            Exps (I) := Integer (A (A'First + (J - 1) * 7 + I + 1));
         end loop;
         Vars (J) := To_Dimension (Exps);
      end loop;
      return Vars;
   end Vars_Of;

   function Dim_Image (D : Dimension) return String is
      Exps : constant Exponent_Array := To_Array (D);
      Text : Unbounded_String;
   begin
      for I in Exps'Range loop
         Append
           (Text,
            (if I = 0 then "" else ",") & Img (Long_Long_Integer (Exps (I))));
      end loop;
      return To_String (Text);
   end Dim_Image;

   function Err_Image (E : Error) return String
   is (if E.Kind = Invalid_Input
       then "InvalidInput:" & Image (E.Name)
       else "NoValue");

   --  The error column or the value column that the Ada function gives.
   function Outcome (Name, Args : String) return String is
      A : constant Integer_Array :=
        Ints (if Name = "parse_dimension" then "-" else Args);
   begin
      if Name = "rank" then
         declare
            R : constant Natural_Results.Result := Rank (Vars_Of (A));
         begin
            return
              (if R.Ok
               then "|" & Img (Long_Long_Integer (R.Value))
               else Err_Image (R.Err) & "|");
         end;
      elsif Name = "nullspace_basis" then
         declare
            Vars   : constant Dimension_Array :=
              Vars_Of (A (A'First .. A'Last - 1));
            Cap    : constant Natural := Natural (A (A'Last));
            Output : Nullspace.Vector_Array (1 .. Cap);
            R      : constant Natural_Results.Result :=
              Nullspace.Nullspace_Basis (Vars, Output);
            Text   : Unbounded_String;
         begin
            if not R.Ok then
               return Err_Image (R.Err) & "|";
            end if;
            Append (Text, "|" & Img (Long_Long_Integer (R.Value)));
            for V in 1 .. R.Value loop
               for J in 0 .. Vars'Length - 1 loop
                  Append (Text, "," & Img (Output (V) (J)));
               end loop;
            end loop;
            return To_String (Text);
         end;
      elsif Name = "product_dimension" then
         declare
            N : constant Natural := Natural (A (A'First));
            R : constant Dimension_Results.Result :=
              Product_Dimension
                (Vars_Of (A (A'First .. A'First + 7 * N)),
                 A (A'First + 7 * N + 1 .. A'Last));
         begin
            if R.Ok then
               declare
                  Vars : constant Dimension_Array := Vars_Of (A);
                  D    : Dimension := Dimensionless;
               begin
                  for J in Vars'Range loop
                     D :=
                       Dimension_Product
                         (D,
                          Dimension_Power
                            (Vars (J), Integer (A (A'First + 7 * N + J)))
                            .Value)
                         .Value;
                  end loop;
                  Assert (D = R.Value, "dimension operation fixture replay");
               end;
            end if;
            return
              (if R.Ok
               then "|" & Dim_Image (R.Value)
               else Err_Image (R.Err) & "|");
         end;
      elsif Name = "format_dimension" then
         declare
            R : constant Notation.Text_Results.Result :=
              Notation.Format_Dimension
                (To_Dimension ([for I in 0 .. 6 => Integer (A (A'First + I))]),
                 Natural (A (A'First + 7)));
         begin
            return
              (if R.Ok
               then "|" & Image (R.Value)
               else Err_Image (R.Err) & "|");
         end;
      else
         declare
            R : constant Dimension_Results.Result :=
              Notation.Parse_Dimension (Args);
         begin
            return
              (if R.Ok
               then "|" & Dim_Image (R.Value)
               else Err_Image (R.Err) & "|");
         end;
      end if;
   end Outcome;

   --  Given every exact row of the five functions, when it is replayed,
   --  then the value or the error kind and name are those of the fixture.
   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Result : constant Fixture_Reader.Parse_Result :=
        Fixture_Reader.Read ("../tests/fixtures/exact.tsv");
      Rows   : Natural := 0;
      Errors : Natural := 0;
   begin
      Assert (Result.Ok, "exact.tsv: read failed");
      for Row of Result.Data.Rows loop
         declare
            Name  : constant String := To_String (Row (1));
            Error : constant String := To_String (Row (3));
            Value : constant String := To_String (Row (4));
         begin
            if Name
               in "rank"
                | "nullspace_basis"
                | "product_dimension"
                | "format_dimension"
                | "parse_dimension"
            then
               Rows := Rows + 1;
               Errors := Errors + (if Error = "-" then 0 else 1);
               Assert
                 (Outcome (Name, To_String (Row (2)))
                  = (if Error = "-" then "|" & Value else Error & "|"),
                  Name & " " & To_String (Row (2)));
            end if;
         end;
      end loop;
      Assert (Rows > 100 and then Errors > 0, "row counts");
   end Test_Replay;

   --  Given the pendulum, when the echelon form is built, then it has the
   --  rank, pivots and entries of the Rust test.
   procedure Test_Pendulum (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      R : constant Echelon_Results.Result :=
        Make_Echelon ([Time, Ricemath_Dimensional.Length, Mass, Acceleration]);
   begin
      Assert (R.Ok, "pendulum echelon");
      Assert (R.Value.Rank = 3 and then R.Value.Variables = 4, "rank");
      Assert (R.Value.Pivots (0 .. 2) = [0, 1, 2], "pivots");
      Assert (Entry_At (R.Value, 0, 3) = (-2, 1), "entry 0 3");
      Assert (Entry_At (R.Value, 1, 3) = Rational_One, "entry 1 3");
      Assert (Entry_At (R.Value, 2, 3) = Rational_Zero, "entry 2 3");
      Assert (Entry_At (R.Value, 9, 0) = Rational_Zero, "outside");
   end Test_Pendulum;

   --  Given the limits of the input rule, when the rank is taken, then the
   --  errors name "vars" and the limits pass.
   procedure Test_Input_Rule (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      function Name (R : Natural_Results.Result) return String
      is (if R.Ok then "none" else Image (R.Err.Name));
      Empty : constant Dimension_Array (1 .. 0) :=
        [others => Ricemath_Dimensional.Length];
   begin
      Assert (Name (Rank (Empty)) = "vars", "empty");
      Assert
        (Name (Rank ([1 .. 17 => Ricemath_Dimensional.Length])) = "vars",
         "17 variables");
      Assert
        (Rank ([1 .. 16 => Ricemath_Dimensional.Length]) = (True, 1),
         "16 variables");
      Assert (Name (Rank ([(L => 17, others => 0)])) = "vars", "exponent 17");
      Assert (Rank ([(M => 16, L => -16, others => 0)]) = (True, 1), "16");
      Assert (Rank ([1 .. 3 => Dimensionless]) = (True, 0), "dimensionless");
   end Test_Input_Rule;

   --  Given two variables, when products are taken, then the Rust results
   --  and error kinds come out.
   procedure Test_Products (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Vars : constant Dimension_Array := [Ricemath_Dimensional.Length, Time];
   begin
      Assert (Product_Dimension (Vars, [1, -1]) = (True, Speed), "speed");
      Assert
        (Image (Product_Dimension (Vars, [1]).Err.Name) = "exponents",
         "count");
      Assert
        (Product_Dimension (Vars, [2**40, 0]).Err.Kind = No_Value, "overflow");
   end Test_Products;

   --  Given gcd and lcm inputs, when they are computed, then the Rust
   --  results and the overflow errors come out.
   procedure Test_Gcd_Lcm (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Nullspace;
      Low : constant Long_Long_Integer := Long_Long_Integer'First;
   begin
      Assert (Checked_Gcd (-6, 15) = (True, 3), "gcd -6 15");
      Assert (Checked_Gcd (0, -4) = (True, 4), "gcd 0 -4");
      Assert (Checked_Gcd (0, 0) = (True, 0), "gcd 0 0");
      Assert (Checked_Lcm (4, 6) = (True, 12), "lcm 4 6");
      Assert (Checked_Lcm (-3, 5) = (True, 15), "lcm -3 5");
      Assert (Checked_Lcm (0, 5) = (True, 0), "lcm 0 5");
      Assert (not Checked_Gcd (Low, 1).Ok, "gcd min");
      Assert (not Checked_Lcm (Low, 2).Ok, "lcm min");
      Assert (not Checked_Lcm (Long_Long_Integer'Last, 3).Ok, "lcm max");
      Assert (Checked_Lcm (0, Low) = (True, 0), "lcm zero first");
      Assert (Checked_Lcm (Low, 0) = (True, 0), "lcm zero second");
   end Test_Gcd_Lcm;

   --  Given the doc examples of notation.rs, when they run, then they hold.
   procedure Test_Notation (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Notation;
   begin
      Assert (Image (Format_Dimension (Area, 8).Value) = "L^2", "area");
      Assert (Parse_Dimension ("M L^-1 T^-2") = (True, Pressure), "pressure");
      Assert (not Parse_Dimension ("L/T").Ok, "L/T");
      Assert (Parse_Dimension ("1 L").Err.Kind = Invalid_Input, "1 L");
      Assert
        (Parse_Dimension ("Theta^-1*L")
         = (True, (L => 1, Theta => -1, others => 0)),
         "Theta");
   end Test_Notation;

   --  Given convection variables, when columns are permuted, then rank is
   --  unchanged and the named groups have dimension one (tests/matrix.rs).
   procedure Test_Matrix_Properties
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Vars   : constant Dimension_Array :=
        [Heat_Transfer_Coefficient,
         Ricemath_Dimensional.Length,
         Thermal_Conductivity,
         Speed,
         Density,
         Dynamic_Viscosity,
         Specific_Heat];
      Turned : Dimension_Array (1 .. 7);
      E      : constant Echelon_Results.Result := Make_Echelon (Vars);
      type Powers is array (1 .. 3) of Integer_Array (1 .. 7);
      Groups : constant Powers :=
        [[1, 1, -1, 0, 0, 0, 0],
         [0, 1, 0, 1, 1, -1, 0],
         [0, 0, -1, 0, 0, 1, 1]];
   begin
      Assert (E.Ok, "convection echelon");
      Assert (Rank (E.Value) = 4, "rank accessor");
      Assert (Variables (E.Value) = 7, "variables accessor");
      Assert (Pivots (E.Value) = [0, 1, 3, 4], "pivot accessor");
      for J in Turned'Range loop
         Turned (J) := Vars ((J + 2) mod 7 + 1);
      end loop;
      Assert (Rank (Turned) = (True, 4), "rotated rank");
      Turned := [for J in 1 .. 7 => Vars (8 - J)];
      Assert (Rank (Turned) = (True, 4), "reversed rank");
      for G of Groups loop
         Assert
           (Product_Dimension (Vars, G) = (True, Dimensionless),
            "named group");
      end loop;
      Assert
        (Product_Dimension (Vars, [1, 0, 0, 0, 0, 0, 0])
         = (True, Heat_Transfer_Coefficient),
         "identity product");
      Assert
        (Pivots (Make_Echelon ([Dimensionless]).Value)'Length = 0,
         "empty pivot slice");
   end Test_Matrix_Properties;

   --  Given every successful basis fixture, when its vectors are tested,
   --  then they are primitive, dimensionless and leave unused rows intact.
   procedure Test_Basis_Properties
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Data : constant Fixture_Reader.Parse_Result :=
        Fixture_Reader.Read ("../tests/fixtures/exact.tsv");
   begin
      Assert (Data.Ok, "basis fixture read");
      for Row of Data.Data.Rows loop
         if To_String (Row (1)) = "nullspace_basis"
           and then To_String (Row (3)) = "-"
         then
            declare
               A       : constant Integer_Array := Ints (To_String (Row (2)));
               Vars    : constant Dimension_Array := Vars_Of (A);
               E       : constant Echelon := Make_Echelon (Vars).Value;
               Output  :
                 Nullspace.Vector_Array (3 .. 3 + Natural (A (A'Last))) :=
                   [others => [others => 7]];
               R       : constant Natural_Results.Result :=
                 Nullspace.Nullspace_Basis (Vars, Output);
               Written : Natural := 0;
            begin
               Assert (R.Ok, "basis success");
               Assert (R.Value = Vars'Length - E.Rank, "nullity");
               for Free in 0 .. Vars'Length - 1 loop
                  if not (for some P of Pivots (E) => P = Free) then
                     declare
                        V    : constant Nullspace.Vector :=
                          Output (Output'First + Written);
                        G    : Long_Long_Integer := 0;
                        Exps : Integer_Array (8 .. 7 + Vars'Length);
                     begin
                        for J in 0 .. Vars'Length - 1 loop
                           Exps (Exps'First + J) := V (J);
                           G := Nullspace.Checked_Gcd (G, V (J)).Value;
                        end loop;
                        Assert (G = 1, "primitive vector");
                        Assert
                          (Product_Dimension (Vars, Exps)
                           = (True, Dimensionless),
                           "kernel vector");
                        Assert (V (Free) > 0, "free entry positive");
                        for Other in 0 .. Vars'Length - 1 loop
                           if Other /= Free
                             and then not (for some P of Pivots (E) =>
                                             P = Other)
                           then
                              Assert (V (Other) = 0, "other free entry");
                           end if;
                        end loop;
                        Assert
                          ((for all J in Vars'Length .. Max_Variables - 1 =>
                              V (J) = 0),
                           "vector padding");
                     end;
                     Written := Written + 1;
                  end if;
               end loop;
               Assert
                 ((for all J in Output'First + R.Value .. Output'Last =>
                     (for all V of Output (J) => V = 7)),
                  "output tail");
            end;
         end if;
      end loop;
   end Test_Basis_Properties;

   --  Given every named dimension and i32 limits, when formatted, then
   --  parsing restores it and exact and short byte capacities are checked.
   procedure Test_Notation_Boundaries
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      use Notation;
      Theta_Bytes : constant String :=
        [Character'Val (16#CE#), Character'Val (16#98#)];
      Dot         : constant String :=
        [Character'Val (16#C2#), Character'Val (16#B7#)];
      Dims        : constant Dimension_Array :=
        [Dimensionless,
         Mass,
         Ricemath_Dimensional.Length,
         Time,
         Current,
         Temperature,
         Amount,
         Luminous_Intensity,
         Area,
         Volume,
         Frequency,
         Speed,
         Acceleration,
         Force,
         Pressure,
         Energy,
         Power,
         Density,
         Dynamic_Viscosity,
         Diffusivity,
         Surface_Tension,
         Specific_Heat,
         Thermal_Conductivity,
         Heat_Transfer_Coefficient,
         Expansion_Coefficient,
         (Integer'Last, Integer'First, 0, 1, -1, 7, -7),
         (others => Integer'First)];
   begin
      for D of Dims loop
         declare
            R     : constant Text_Results.Result := Format_Dimension (D, 100);
            N     : constant Natural := R.Value.Length;
            Exact : constant Text_Results.Result := Format_Dimension (D, N);
            Short : constant Text_Results.Result :=
              Format_Dimension (D, N - 1);
         begin
            Assert
              (Parse_Dimension (Image (R.Value)) = (True, D), "round trip");
            Assert (Exact.Ok and then Exact.Value = R.Value, "exact buffer");
            Assert
              (not Short.Ok
               and then Short.Err
                        = Invalid ("buf", "is too short for the text"),
               "short buffer");
         end;
      end loop;
      Assert
        (Parse_Dimension ("Theta^+01 " & Theta_Bytes & "^-1")
         = (True, Dimensionless),
         "temperature aliases");
      Assert
        (Parse_Dimension (Dot & "* M" & Dot & Dot & "L^-1* T^-2 " & Dot)
         = (True, Pressure),
         "UTF-8 separators");
      Assert (Parse_Dimension ("L L L") = (True, Volume), "repeated symbols");
      Assert
        (Parse_Dimension ("I^-1 I") = (True, Dimensionless), "cancellation");
   end Test_Notation_Boundaries;

   --  Given invalid grammar and overflowing sums, when parsed, then errors
   --  preserve the kind, argument name and text of tests/notation.rs.
   procedure Test_Invalid_Notation
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      procedure Bad (S : String);
      procedure Bad (S : String) is
         R : constant Dimension_Results.Result := Notation.Parse_Dimension (S);
      begin
         Assert
           (not R.Ok
            and then R.Err
                     = Invalid
                         ("text",
                          "must follow the dimension notation grammar"),
            S);
      end Bad;
   begin
      Bad ("");
      Bad (" *" & Character'Val (16#C2#) & Character'Val (16#B7#) & " ");
      Bad ("1 M");
      Bad ("M 1");
      Bad ("1 1");
      Bad ("M" & Character'Val (9) & "L");
      Bad ("M/L");
      Bad ("M.L");
      Bad ("m");
      Bad ([Character'Val (16#CE#), Character'Val (16#B8#)]);
      Bad ("M^");
      Bad ("M^+");
      Bad ("M^--1");
      Bad
        ("M^"
         & Character'Val (16#EF#)
         & Character'Val (16#BC#)
         & Character'Val (16#91#));
      Bad ("M^1^2");
      Bad ("M^2147483648");
      Bad ("M^-2147483649");
      Assert
        (Notation.Parse_Dimension ("M^2147483647 M").Err.Kind = No_Value,
         "positive sum overflow");
      Assert
        (Notation.Parse_Dimension ("M^-2147483648 M^-1").Err.Kind = No_Value,
         "negative sum overflow");
   end Test_Invalid_Notation;

   --  Given pipe-flow dimensions, when a basis is written, then four groups
   --  are returned and the output tail stays filled (tests/nullspace.rs).
   procedure Test_Pipe_Flow (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Vars   : constant Dimension_Array :=
        [Pressure,
         Ricemath_Dimensional.Length,
         Ricemath_Dimensional.Length,
         Density,
         Dynamic_Viscosity,
         Speed,
         Ricemath_Dimensional.Length];
      Output : Nullspace.Vector_Array (0 .. 7) := [others => [others => 7]];
      R      : constant Natural_Results.Result :=
        Nullspace.Nullspace_Basis (Vars, Output);
   begin
      Assert (Rank (Vars) = (True, 3), "pipe-flow rank");
      Assert (R = (True, 4), "pipe-flow nullity");
      Assert
        ((for all J in 4 .. 7 => (for all V of Output (J) => V = 7)),
         "pipe-flow tail");
   end Test_Pipe_Flow;

   --  Given invalid variables and short arguments, when checked, then vars
   --  wins; wide products cancel before narrowing the final exponent.
   procedure Test_Error_Order (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Vars     : constant Dimension_Array (5 .. 6) :=
        [others => (L => 16, others => 0)];
      Empty    : constant Integer_Array (1 .. 0) := [others => 0];
      Bad_Vars : constant Dimension_Array (1 .. 0) :=
        [others => Dimensionless];
      Output   : Nullspace.Vector_Array (1 .. 0);
      P        : constant Dimension_Results.Result :=
        Product_Dimension (Bad_Vars, Empty);
      N        : constant Natural_Results.Result :=
        Nullspace.Nullspace_Basis (Bad_Vars, Output);
      Short    : constant Natural_Results.Result :=
        Nullspace.Nullspace_Basis ([Dimensionless], Output);
   begin
      Assert
        (not P.Ok
         and then P.Err = Invalid ("vars", "must hold 1 to 16 variables"),
         "product order");
      Assert
        (not N.Ok
         and then N.Err = Invalid ("vars", "must hold 1 to 16 variables"),
         "basis order");
      Assert
        (not Short.Ok
         and then Short.Err
                  = Invalid ("out", "must hold vars.len() - rank vectors"),
         "short output");
      Assert
        (Product_Dimension
           (Vars, [Long_Long_Integer'Last, -Long_Long_Integer'Last])
         = (True, Dimensionless),
         "wide cancellation");
   end Test_Error_Order;

   overriding
   function Name (T : Case_Type) return AUnit.Message_String
   is (AUnit.Format ("Exact fixture rows and Rust tests"));

   --  Given generated repeating rows, when exact operations are replayed,
   --  then dimensions and fractions agree with independent wide arithmetic.
   procedure Test_Exact_Operations
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      use type Rational_Results.Result;
      Data : constant Fixture_Reader.Parse_Result :=
        Fixture_Reader.Read ("../tests/data/repeating.tsv");
      Rows : Natural := 0;
   begin
      Assert (Data.Ok, "repeating data");
      for Row of Data.Data.Rows loop
         if To_String (Row (1)) = "repeating_by_preference"
           and then To_String (Row (3)) = "-"
         then
            declare
               A        : constant Integer_Array := Ints (To_String (Row (2)));
               Vars     : constant Dimension_Array := Vars_Of (A);
               E        : constant Echelon_Results.Result :=
                 Make_Echelon (Vars);
               Expected : constant Integer_Array := Ints (To_String (Row (4)));
            begin
               Rows := Rows + 1;
               Assert (E.Ok, "replayed echelon");
               Assert (E.Value.Rank = Natural (Expected (1)), "replayed rank");
               for D of Vars loop
                  Assert
                    (Dimension_Product (D, D) = Dimension_Power (D, 2),
                     "product and power");
                  Assert
                    (Dimension_Quotient (D, D) = (True, Dimensionless),
                     "quotient identity");
                  Assert
                    (Dimension_Power (D, -1)
                     = Dimension_Quotient (Dimensionless, D),
                     "negative power");
                  for X of To_Array (D) loop
                     declare
                        R  : constant Rational := Reduce (Wide (X), 3).Value;
                        S  : constant Rational :=
                          Reduce (Wide (X) + 1, 2).Value;
                        RN : constant Wide := Wide (R.Num);
                        RD : constant Wide := Wide (R.Den);
                        SN : constant Wide := Wide (S.Num);
                        SD : constant Wide := Wide (S.Den);
                     begin
                        Assert
                          (Checked_Add (R, S)
                           = Reduce (RN * SD + SN * RD, RD * SD),
                           "add");
                        Assert
                          (Checked_Sub (R, S)
                           = Reduce (RN * SD - SN * RD, RD * SD),
                           "sub");
                        Assert
                          (Checked_Mul (R, S) = Reduce (RN * SN, RD * SD),
                           "mul");
                        Assert (Checked_Neg (R) = Reduce (-RN, RD), "neg");
                        Assert
                          (Checked_Div (R, S) = Reduce (RN * SD, RD * SN),
                           "div");
                     end;
                  end loop;
               end loop;
            end;
         end if;
      end loop;
      Assert (Rows > 0, "operation replay rows");
   end Test_Exact_Operations;

   --  Given integer limits, when checked operations overflow, then they
   --  return No_Value while cancellation and zero powers remain valid.
   procedure Test_Operation_Limits
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      use type Rational_Results.Result;
      High   : constant Rational := (Long_Long_Integer'Last, 1);
      Low    : constant Rational := (Long_Long_Integer'First, 1);
      Top    : constant Dimension := (M => Integer'Last, others => 0);
      Bottom : constant Dimension := (M => Integer'First, others => 0);
   begin
      Assert (Checked_Add (High, Rational_One).Err.Kind = No_Value, "add");
      Assert (Checked_Sub (Low, Rational_One).Err.Kind = No_Value, "sub");
      Assert (Checked_Mul (High, (2, 1)).Err.Kind = No_Value, "mul");
      Assert (Checked_Neg (Low).Err.Kind = No_Value, "neg");
      Assert
        (Checked_Mul (High, (1, High.Num)) = (True, Rational_One),
         "reduce before narrowing");
      Assert (Checked_Sub (Low, Low) = (True, Rational_Zero), "cancellation");
      Assert (Reduce (0, -5) = (True, Rational_Zero), "zero reduction");
      Assert (Reduce (1, 0).Err.Kind = Invalid_Input, "zero denominator");
      Assert
        (Checked_Div (High, Rational_Zero).Err.Kind = Invalid_Input,
         "zero divisor");
      Assert (Dimension_Product (Top, Mass).Err.Kind = No_Value, "product");
      Assert
        (Dimension_Quotient (Bottom, Mass).Err.Kind = No_Value, "quotient");
      Assert (Dimension_Power (Bottom, -1).Err.Kind = No_Value, "power");
      Assert (Dimension_Power (Top, 0) = (True, Dimensionless), "zero power");
      Assert (Dimension_Power (Top, 1) = (True, Top), "large valid exponent");
   end Test_Operation_Limits;

   overriding
   procedure Register_Tests (T : in out Case_Type) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine
        (T, Test_Exact_Operations'Access, "exact operations replay");
      Register_Routine
        (T, Test_Operation_Limits'Access, "exact operation limits");
      Register_Routine (T, Test_Pipe_Flow'Access, "pipe-flow groups");
      Register_Routine
        (T, Test_Error_Order'Access, "error order and wide sums");
      Register_Routine (T, Test_Invalid_Notation'Access, "invalid notation");
      Register_Routine (T, Test_Matrix_Properties'Access, "matrix properties");
      Register_Routine (T, Test_Basis_Properties'Access, "basis properties");
      Register_Routine
        (T, Test_Notation_Boundaries'Access, "notation boundaries");
      Register_Routine (T, Test_Replay'Access, "exact fixture replay");
      Register_Routine (T, Test_Pendulum'Access, "echelon of the pendulum");
      Register_Routine (T, Test_Input_Rule'Access, "input rule");
      Register_Routine (T, Test_Products'Access, "products");
      Register_Routine (T, Test_Gcd_Lcm'Access, "gcd and lcm");
      Register_Routine (T, Test_Notation'Access, "notation examples");
   end Register_Tests;

end Exact_Tests;
