--  Float-generic part of the library. Later rows add the functions here.

generic
   type Real is digits <>;
package Ricemath_Dimensional.Generic_Real
  with SPARK_Mode => Off  --  float arithmetic
is

   --  True when V is neither NaN nor infinite.
   function Is_Finite (V : Real) return Boolean;

end Ricemath_Dimensional.Generic_Real;
