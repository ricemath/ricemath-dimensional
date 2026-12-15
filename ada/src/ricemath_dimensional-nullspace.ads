--  Port of src/nullspace.rs: a basis of the integer null space of the
--  matrix of exponents, one primitive vector for each free column.

with Ricemath_Dimensional.Matrix;

package Ricemath_Dimensional.Nullspace
  with SPARK_Mode => Off  --  checked integer arithmetic
is
   use Ricemath_Dimensional.Matrix;

   type Vector is array (0 .. Max_Variables - 1) of Long_Long_Integer;
   type Vector_Array is array (Natural range <>) of Vector;

   package Long_Results is new Results (Long_Long_Integer);
   package Vector_Results is new Results (Vector);

   --  Greatest common divisor of |A| and |B|. No_Value when |A| or |B|
   --  does not fit.
   function Checked_Gcd (A, B : Long_Long_Integer) return Long_Results.Result;
   --  Least common multiple of |A| and |B|; 0 when A or B is 0.
   function Checked_Lcm (A, B : Long_Long_Integer) return Long_Results.Result;

   --  Writes vars - rank vectors to Output (first ones first) and gives
   --  their count. Each vector solves sum (v (j) * Vars (j)) = 0, has gcd 1
   --  and a positive entry at its free column.
   --  Invalid_Input "vars" (Check_Variables), "out" when Output has fewer
   --  than vars - rank slots; No_Value when an exact value does not fit.
   function Nullspace_Basis
     (Vars : Dimension_Array; Output : in out Vector_Array)
      return Natural_Results.Result;
end Ricemath_Dimensional.Nullspace;
