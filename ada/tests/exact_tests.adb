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

   overriding
   function Name (T : Case_Type) return AUnit.Message_String
   is (AUnit.Format ("Exact fixture rows and Rust tests"));

   overriding
   procedure Register_Tests (T : in out Case_Type) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Replay'Access, "exact fixture replay");
      Register_Routine (T, Test_Pendulum'Access, "echelon of the pendulum");
      Register_Routine (T, Test_Input_Rule'Access, "input rule");
      Register_Routine (T, Test_Products'Access, "products");
      Register_Routine (T, Test_Gcd_Lcm'Access, "gcd and lcm");
      Register_Routine (T, Test_Notation'Access, "notation examples");
   end Register_Tests;

end Exact_Tests;
