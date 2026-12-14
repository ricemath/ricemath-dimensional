package body Ricemath_Dimensional.Generic_Real
  with SPARK_Mode => Off  --  float arithmetic
is

   function Is_Finite (V : Real) return Boolean is
   begin
      return V = V and then abs V <= Real'Last;
   end Is_Finite;

end Ricemath_Dimensional.Generic_Real;
