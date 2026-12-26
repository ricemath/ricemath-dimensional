with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Unchecked_Conversion;

package body Ricemath_Dimensional.Float_Ops
  with SPARK_Mode => Off  --  float arithmetic and bit conversion
is

   package Elementary is new Ada.Numerics.Generic_Elementary_Functions (Real);

   function Real_Bits is new Ada.Unchecked_Conversion (Real, Bits);
   function Bits_Real is new Ada.Unchecked_Conversion (Bits, Real);

   Sig_Bits   : constant Natural := Real'Machine_Mantissa - 1;
   Exp_Bits   : constant Natural := Bits'Size - 1 - Sig_Bits;
   Sig_Count  : constant Bits := 2**Sig_Bits;
   Exp_Count  : constant Bits := 2**Exp_Bits;
   Sign_Count : constant Bits := 2**(Bits'Size - 1);
   Exp_Bias   : constant Integer := Integer (Exp_Count / 2) - 1;

   --  The scale values of src: 2**Emax, 2**Emin and 2**(Sig_Bits + 1).
   function Pow2_Field (Field : Integer) return Real
   is (Bits_Real (Bits (Field) * Sig_Count));

   function To_Bits (X : Real) return Bits
   is (Real_Bits (X));

   function From_Bits (B : Bits) return Real
   is (Bits_Real (B));

   function Epsilon return Real
   is (Real'Scaling (1.0, 1 - Real'Machine_Mantissa));

   function Min_Positive return Real
   is (Real'Scaling (1.0, Real'Machine_Emin - 1));

   function Mantissa_Digits return Positive
   is (Real'Machine_Mantissa);

   function Nan return Real
   is (Bits_Real ((Exp_Count - 1) * Sig_Count + Sig_Count / 2));

   function Is_Nan (X : Real) return Boolean
   is (X /= X);

   function Is_Finite (X : Real) return Boolean
   is ((Real_Bits (X) / Sig_Count) mod Exp_Count /= Exp_Count - 1);

   function From_F64 (V : Long_Float) return Real
   is (Real (V));

   function To_F64 (X : Real) return Long_Float
   is (Long_Float (X));

   function Abs_Value (X : Real) return Real
   is (Bits_Real (Real_Bits (X) mod Sign_Count));

   function Sqrt (X : Real) return Real is
   begin
      goto Here;
      <<Here>>
      if Is_Nan (X) then
         return X;
      elsif X < 0.0 then
         return Nan;
      elsif X = 0.0 or else not Is_Finite (X) then
         return X;
      else
         return Elementary.Sqrt (X);
      end if;
   end Sqrt;

   function Frexp (X : Real) return Frexp_Result is
      Value : Real := X;
      Shift : Integer := 0;
      Y     : Bits := Real_Bits (X);
      EE    : Integer := Integer ((Y / Sig_Count) mod Exp_Count);
   begin
      if EE = 0 then
         if X = 0.0 then
            return (X, 0);
         end if;
         --  A subnormal value: scale by 2**64 (exact), then correct.
         Value := X * Pow2_Field (Exp_Bias + 64);
         Shift := -64;
         Y := Real_Bits (Value);
         EE := Integer ((Y / Sig_Count) mod Exp_Count);
      elsif EE = Integer (Exp_Count) - 1 then
         return (X, 0);
      end if;
      Y :=
        (Y / Sign_Count)
        * Sign_Count
        + Y mod Sig_Count
        + Bits (Exp_Bias - 1) * Sig_Count;
      return (Bits_Real (Y), EE - (Exp_Bias - 1) + Shift);
   end Frexp;

   function Scalbn (X : Real; N : Integer) return Real is
      Exp_Max : constant Integer := Exp_Bias;
      Exp_Min : constant Integer := 1 - Exp_Bias;
      Total   : constant Integer := Sig_Bits + 1;
      Max_Pow : constant Real := Pow2_Field (2 * Exp_Bias);
      Mul     : constant Real :=
        Pow2_Field (1) * Pow2_Field (Total + Exp_Bias);
      Add     : constant Integer := -Exp_Min - Total;
      Value   : Real := X;
      Count   : Integer := N;
   begin
      if Count > Exp_Max then
         Value := Value * Max_Pow;
         Count := Count - Exp_Max;
         if Count > Exp_Max then
            Value := Value * Max_Pow;
            Count := Count - Exp_Max;
            Count := Integer'Min (Count, Exp_Max);
         end if;
      elsif Count < Exp_Min then
         Value := Value * Mul;
         Count := Count + Add;
         if Count < Exp_Min then
            Value := Value * Mul;
            Count := Count + Add;
            Count := Integer'Max (Count, Exp_Min);
         end if;
      end if;
      return Value * Pow2_Field (Exp_Bias + Count);
   end Scalbn;

   function Ldexp (X : Real; N : Integer) return Real
   is (Scalbn (X, N));

end Ricemath_Dimensional.Float_Ops;
