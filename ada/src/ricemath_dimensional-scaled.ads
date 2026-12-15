--  Shared checks and scaled products from src/error.rs and src/scaled.rs.

generic
   type Real is digits <>;
package Ricemath_Dimensional.Scaled with
    SPARK_Mode => Off  --  float arithmetic
is
   type Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Real;

         when False =>
            Fault : Error;
      end case;
   end record;
   type Values is array (Positive range <>) of Real;
   type Rule is (P, N, F);
   type Rules is array (Positive range <>) of Rule;
   type Names is array (Positive range <>) of Text;
   --  Check A in signature order, then prod(Num)/prod(Den), optionally rooted.
   --  P: finite > 0; N: finite >= 0; F: finite. Invalid_Input names the
   --  first invalid input. No_Value means that the result is not finite.
   function Compute
     (A, Num, Den : Values; Labels : Names; R : Rules; Root : Boolean := False)
      return Result;
end Ricemath_Dimensional.Scaled;
