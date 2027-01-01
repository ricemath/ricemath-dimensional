--  Port of src/matrix.rs and the exact arithmetic of src/rational.rs that
--  it needs. Indexes are 0-based, as in Rust. An error is a value.

package Ricemath_Dimensional.Matrix
  with SPARK_Mode => Off  --  checked 128-bit integer arithmetic
is
   generic
      type Item is private;
   package Results is
      type Result (Ok : Boolean := False) is record
         case Ok is
            when True =>
               Value : Item;

            when False =>
               Err : Error;
         end case;
      end record;
   end Results;

   package Natural_Results is new Results (Natural);
   package Rational_Results is new Results (Rational);
   package Dimension_Results is new Results (Dimension);

   type Wide is range -2**127 .. 2**127 - 1;
   type Dimension_Array is array (Positive range <>) of Dimension;
   type Integer_Array is array (Positive range <>) of Long_Long_Integer;
   type Exponent_Array is array (0 .. Base_Count - 1) of Integer;

   function To_Array (D : Dimension) return Exponent_Array
   is ([D.M, D.L, D.T, D.I, D.Theta, D.N, D.J]);
   function To_Dimension (A : Exponent_Array) return Dimension
   is (A (0), A (1), A (2), A (3), A (4), A (5), A (6));

   --  The error of a result that does not fit its integer type.
   function Too_Large return Error;

   --  Num / Den in lowest terms, Den > 0.
   --  Invalid_Input "divisor" when Den = 0; No_Value when it does not fit.
   function Reduce (Num, Den : Wide) return Rational_Results.Result;
   --  Reduced sum, difference and product; No_Value on overflow.
   --  Inputs are reduced rationals with positive denominators.
   function Checked_Add (A, B : Rational) return Rational_Results.Result;
   function Checked_Sub (A, B : Rational) return Rational_Results.Result;
   function Checked_Mul (A, B : Rational) return Rational_Results.Result;
   --  A / B. Errors as Reduce.
   function Checked_Div (A, B : Rational) return Rational_Results.Result;
   --  -A. No_Value when it does not fit.
   function Checked_Neg (A : Rational) return Rational_Results.Result;
   --  A - F * P with one reduction. Errors as Reduce.
   function Sub_Mul (A, F, P : Rational) return Rational_Results.Result;

   --  Combine all seven base exponents without the matrix input bound.
   --  No_Value when any result exponent does not fit Integer.
   function Dimension_Product
     (A, B : Dimension) return Dimension_Results.Result;
   function Dimension_Quotient
     (A, B : Dimension) return Dimension_Results.Result;
   function Dimension_Power
     (A : Dimension; K : Integer) return Dimension_Results.Result;

   --  Invalid_Input "vars" unless 1 to Max_Variables variables, each
   --  exponent at most Max_Exponent in magnitude. Value = Vars'Length.
   function Check_Variables
     (Vars : Dimension_Array) return Natural_Results.Result;

   type Row_Array is
     array (0 .. Base_Count - 1, 0 .. Max_Variables - 1) of Rational;
   type Pivot_Array is array (0 .. Base_Count - 1) of Natural;

   --  The reduced row echelon form of the matrix of exponents
   --  (rows: base dimensions, columns: variables).
   type Echelon is record
      Rows      : Row_Array := [others => [others => (Num => 0, Den => 1)]];
      Pivots    : Pivot_Array := [others => 0];
      Rank      : Natural := 0;
      Variables : Natural := 0;
   end record;

   package Echelon_Results is new Results (Echelon);

   --  Gauss-Jordan elimination over Rational. Errors of Check_Variables
   --  and Reduce.
   function Make_Echelon
     (Vars : Dimension_Array) return Echelon_Results.Result;
   --  Unitless count of pivot columns; cannot fail.
   function Rank (E : Echelon) return Natural;
   --  Unitless count of input columns; cannot fail.
   function Variables (E : Echelon) return Natural;
   type Column_Array is array (Natural range <>) of Natural;
   --  Increasing unitless pivot column indices, Rank (E) entries; no errors.
   function Pivots (E : Echelon) return Column_Array;
   --  Entry (Row, Column); zero outside the matrix.
   function Entry_At (E : Echelon; Row, Column : Natural) return Rational;
   --  The rank of the matrix. Errors as Make_Echelon.
   function Rank (Vars : Dimension_Array) return Natural_Results.Result;
   --  The dimension of prod (Vars (i) ** Exponents (i)).
   --  Invalid_Input "exponents" when the counts differ; No_Value on overflow.
   function Product_Dimension
     (Vars : Dimension_Array; Exponents : Integer_Array)
      return Dimension_Results.Result;
end Ricemath_Dimensional.Matrix;
