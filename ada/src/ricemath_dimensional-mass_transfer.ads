with Ricemath_Dimensional.Convection;

generic
   type Real is digits <>;
package Ricemath_Dimensional.Mass_Transfer with
    SPARK_Mode => Off  --  float arithmetic
is
   package Arithmetic is new Ricemath_Dimensional.Convection (Real);
   subtype Result is Arithmetic.Result;
   subtype Measured is Arithmetic.Measured;
   subtype Measured_Result is Arithmetic.Measured_Result;
   subtype Correlation_Matrix is Arithmetic.Correlation_Matrix;
   function Independent return Correlation_Matrix
   renames Arithmetic.Independent;
   use Arithmetic;
   function "+" (S : String) return Text renames To_Text;
   function "+" (X : Real) return Values
   is ([X]);
   --  Port of src/mass.rs. The parent already has a Mass constant.
   --  Dimensionless results in coherent SI units.
   --  Inputs are checked in argument order. No_Value means overflow.
   --  Sc = nu / d; nu, d m**2/s.
   --  Invalid_Input: first nonfinite input or nu, d <= 0.
   function Schmidt (Nu, D : Real) return Result
   is (Compute ([Nu, D], +Nu, +D, [+"nu", +"d"], [P, P]));
   --  Sh = hm l / d; hm m/s, l m, d m**2/s.
   --  Invalid_Input: first nonfinite input or l, d <= 0 or hm < 0.
   function Sherwood (Hm, L, D : Real) return Result
   is (Compute ([Hm, L, D], [Hm, L], +D, [+"hm", +"l", +"d"], [N, P, P]));
   --  Le = alpha / d; alpha, d m**2/s.
   --  Invalid_Input: first nonfinite input or alpha, d <= 0.
   function Lewis (Alpha, D : Real) return Result
   is (Compute ([Alpha, D], +Alpha, +D, [+"alpha", +"d"], [P, P]));
   --  Pe_m = v l / d; v m/s, l m, d m**2/s.
   --  Invalid_Input: first nonfinite input or l, d <= 0 or v < 0.
   function Mass_Peclet (V, L, D : Real) return Result
   is (Compute ([V, L, D], [V, L], +D, [+"v", +"l", +"d"], [N, P, P]));
   --  Da = k l / v; k 1/s, l m, v m/s.
   --  Invalid_Input: first nonfinite input or l, v <= 0 or k < 0.
   function Damkohler (K, L, V : Real) return Result
   is (Compute ([K, L, V], [K, L], +V, [+"k", +"l", +"v"], [N, P, P]));
   --  phi = sqrt(l**2 k / d); l m, k 1/s, d m**2/s.
   --  Invalid_Input: first nonfinite input or d <= 0 or l, k < 0.
   function Thiele_Modulus (L, K, D : Real) return Result
   is (Compute
         ([L, K, D], [L, L, K], +D, [+"l", +"k", +"d"], [N, N, P], True));
   --  St_m = hm / v; hm, v m/s.
   --  Invalid_Input: first nonfinite input or v <= 0 or hm < 0.
   function Mass_Stanton (Hm, V : Real) return Result
   is (Compute ([Hm, V], +Hm, +V, [+"hm", +"v"], [N, P]));
   --  Bi_m = hm l / d; hm m/s, l m, d m**2/s.
   --  Invalid_Input: first nonfinite input or l, d <= 0 or hm < 0.
   function Mass_Biot (Hm, L, D : Real) return Result
   is (Compute ([Hm, L, D], [Hm, L], +D, [+"hm", +"l", +"d"], [N, P, P]));
   --  Measured forms: same names, one Measured per input in plain order.
   --  Corr defaults to independent inputs. Plain calls do not change.
   function Schmidt
     (Nu, D : Measured;
      Corr : Correlation_Matrix := Independent)
      return Measured_Result
   is (Propagate
         ([Nu, D],
          [2, -2],
          [+"nu", +"d"],
          [P, P],
          Schmidt (Nu.Value, D.Value),
          Corr));

   function Sherwood
     (Hm, L, D : Measured;
      Corr : Correlation_Matrix := Independent)
      return Measured_Result
   is (Propagate
         ([Hm, L, D],
          [2, 2, -2],
          [+"hm", +"l", +"d"],
          [N, P, P],
          Sherwood (Hm.Value, L.Value, D.Value),
          Corr));

   function Lewis
     (Alpha, D : Measured;
      Corr : Correlation_Matrix := Independent)
      return Measured_Result
   is (Propagate
         ([Alpha, D],
          [2, -2],
          [+"alpha", +"d"],
          [P, P],
          Lewis (Alpha.Value, D.Value),
          Corr));

   function Mass_Peclet
     (V, L, D : Measured;
      Corr : Correlation_Matrix := Independent)
      return Measured_Result
   is (Propagate
         ([V, L, D],
          [2, 2, -2],
          [+"v", +"l", +"d"],
          [N, P, P],
          Mass_Peclet (V.Value, L.Value, D.Value),
          Corr));

   function Damkohler
     (K, L, V : Measured;
      Corr : Correlation_Matrix := Independent)
      return Measured_Result
   is (Propagate
         ([K, L, V],
          [2, 2, -2],
          [+"k", +"l", +"v"],
          [N, P, P],
          Damkohler (K.Value, L.Value, V.Value),
          Corr));

   function Thiele_Modulus
     (L, K, D : Measured;
      Corr : Correlation_Matrix := Independent)
      return Measured_Result
   is (Propagate
         ([L, K, D],
          [2, 1, -1],
          [+"l", +"k", +"d"],
          [N, N, P],
          Thiele_Modulus (L.Value, K.Value, D.Value),
          Corr));

   function Mass_Stanton
     (Hm, V : Measured;
      Corr : Correlation_Matrix := Independent)
      return Measured_Result
   is (Propagate
         ([Hm, V],
          [2, -2],
          [+"hm", +"v"],
          [N, P],
          Mass_Stanton (Hm.Value, V.Value),
          Corr));

   function Mass_Biot
     (Hm, L, D : Measured;
      Corr : Correlation_Matrix := Independent)
      return Measured_Result
   is (Propagate
         ([Hm, L, D],
          [2, 2, -2],
          [+"hm", +"l", +"d"],
          [N, P, P],
          Mass_Biot (Hm.Value, L.Value, D.Value),
          Corr));

end Ricemath_Dimensional.Mass_Transfer;
