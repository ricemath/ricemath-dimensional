--  Port of the exact part of src/pi.rs: the repeating sets and the pi
--  groups. pi_value and prototype_value (they need sqrt_ratio of
--  src/scaled.rs) are left for a continuation row.

with Ricemath_Dimensional.Matrix;

package Ricemath_Dimensional.Pi
  with SPARK_Mode => Off  --  checked integer arithmetic
is
   use Ricemath_Dimensional.Matrix;

   type Exponent_Row is array (0 .. Max_Variables - 1) of Rational;
   type Row_List is array (Natural range <>) of Exponent_Row;

   package Boolean_Results is new Results (Boolean);

   --  The pivot columns of the echelon form of Vars, rank of them, to
   --  Output (first slots). Indices are unitless.
   --  Invalid_Input "vars" (Check_Variables), "out" when Output holds
   --  fewer than rank slots.
   function Default_Repeating
     (Vars : Dimension_Array; Output : in out Column_Array)
      return Natural_Results.Result;

   --  As Default_Repeating, with the columns taken in the order Order.
   --  Invalid_Input "vars", "order" (not a permutation), "out".
   function Repeating_By_Preference
     (Vars   : Dimension_Array;
      Order  : Column_Array;
      Output : in out Column_Array) return Natural_Results.Result;

   --  Repeating'Length = rank (Vars) = rank of the repeating columns.
   --  Invalid_Input "vars", "repeating" (index too large or twice).
   function Is_Repeating_Set
     (Vars : Dimension_Array; Repeating : Column_Array)
      return Boolean_Results.Result;

   --  Group g is Vars (q) * prod (Vars (repeating (j)) ** a (j)), with
   --  sum (a (j) * Vars (repeating (j))) = -Vars (q); q runs over the
   --  non repeating variables in increasing order. The exponents go to
   --  Output (g); rows from the group count on are not changed. Gives
   --  vars - rank. Exponents are unitless rationals.
   --  Invalid_Input "vars", "repeating", "out"; No_Value when an exact
   --  value does not fit.
   function Pi_Groups
     (Vars      : Dimension_Array;
      Repeating : Column_Array;
      Output    : in out Row_List) return Natural_Results.Result;
end Ricemath_Dimensional.Pi;
