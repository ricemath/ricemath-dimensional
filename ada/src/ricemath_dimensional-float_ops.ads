--  The helpers of the Rust Float trait (src/float.rs) for one float type,
--  and the libm functions that the trait calls: sqrt, frexp and ldexp
--  (scalbn). The ports follow libm 0.2.16 (Cargo.lock), MIT licence:
--  Copyright (c) the authors of the libm crate and of the musl libc
--  (frexp, scalbn). See NOTICE of the repository for the licence texts.
--
--  Bits is the unsigned type with the same size as Real.

generic
   type Real is digits <>;
   type Bits is mod <>;
package Ricemath_Dimensional.Float_Ops with
    SPARK_Mode => Off  --  float arithmetic and bit conversion
is

   type Frexp_Result is record
      Mantissa : Real;
      Exponent : Integer;
   end record;

   --  The IEEE 754 bit pattern of X, and the value of a bit pattern.
   function To_Bits (X : Real) return Bits;
   function From_Bits (B : Bits) return Real;

   --  Float::EPSILON, MIN_POSITIVE, MANTISSA_DIGITS.
   function Epsilon return Real;
   function Min_Positive return Real;
   function Mantissa_Digits return Positive;

   function Nan return Real;
   function Is_Nan (X : Real) return Boolean;
   function Is_Finite (X : Real) return Boolean;

   --  Float::from_f64 (nearest value) and to_f64 (exact).
   function From_F64 (V : Long_Float) return Real;
   function To_F64 (X : Real) return Long_Float;

   --  Float::abs: clears the sign bit.
   function Abs_Value (X : Real) return Real;

   --  libm sqrt; NaN for a negative argument.
   function Sqrt (X : Real) return Real;

   --  libm frexp: X = M * 2**E with 0.5 <= abs M < 1; (X, 0) for 0, an
   --  infinity and a NaN.
   function Frexp (X : Real) return Frexp_Result;

   --  libm scalbn and ldexp: X * 2**N.
   function Scalbn (X : Real; N : Integer) return Real;
   function Ldexp (X : Real; N : Integer) return Real;

end Ricemath_Dimensional.Float_Ops;
