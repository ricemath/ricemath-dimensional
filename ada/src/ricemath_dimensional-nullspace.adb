package body Ricemath_Dimensional.Nullspace
  with SPARK_Mode => Off  --  checked integer arithmetic
is
   use Long_Results;

   function Checked_Gcd (A, B : Long_Long_Integer) return Result is
      X : Long_Long_Integer := abs A;
      Y : Long_Long_Integer := abs B;
      R : Long_Long_Integer;
   begin
      while Y /= 0 loop
         R := X rem Y;
         X := Y;
         Y := R;
      end loop;
      return (True, X);
   exception
      when Constraint_Error =>
         return (False, Too_Large);
   end Checked_Gcd;

   function Checked_Lcm (A, B : Long_Long_Integer) return Result is
      G : Result;
   begin
      if A = 0 or else B = 0 then
         return (True, 0);
      end if;
      G := Checked_Gcd (A, B);
      return (if G.Ok then (True, abs A / G.Value * abs B) else G);
   exception
      when Constraint_Error =>
         return (False, Too_Large);
   end Checked_Lcm;

   type Rational_Vector is array (0 .. Max_Variables - 1) of Rational;

   --  Scales the rational values to the primitive integer vector.
   function Primitive
     (Values : Rational_Vector; Width : Natural) return Vector_Results.Result;

   package Vector_Results_Body is end Vector_Results_Body;
begin
   null;
end Ricemath_Dimensional.Nullspace;
