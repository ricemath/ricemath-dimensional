with Ricemath_Dimensional.Convection;

generic
   type Real is digits <>;
package Ricemath_Dimensional.Flow with SPARK_Mode => Off  --  float arithmetic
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
   --  Dimensionless results in coherent SI units. Inputs are checked in order.
   --  Invalid_Input: first failed P (> 0), N (>= 0), or F (any sign) rule.
   --  All inputs finite; No_Value: overflow. Rules follow argument order.
   --  Re = rho v l / mu; rho kg/m**3, v m/s, l m, mu Pa s.
   function Reynolds (Rho, V, L, Mu : Real) return Result
   is (Compute
         ([Rho, V, L, Mu],
          [Rho, V, L],
          +Mu,
          [+"rho", +"v", +"l", +"mu"],
          [P, N, P, P]));
   --  Re = v l / nu; v m/s, l m, nu m**2/s.
   function Reynolds_Kinematic (V, L, Nu : Real) return Result
   is (Compute ([V, L, Nu], [V, L], +Nu, [+"v", +"l", +"nu"], [N, P, P]));
   --  Ma = v / c; v and c m/s.
   function Mach (V, C : Real) return Result
   is (Compute ([V, C], +V, +C, [+"v", +"c"], [N, P]));
   --  Fr = sqrt(v v / (g l)); v m/s, g m/s**2, l m.
   function Froude (V, G, L : Real) return Result
   is (Compute
         ([V, G, L], [V, V], [G, L], [+"v", +"g", +"l"], [N, P, P], True));
   --  Eu = dp / (rho v v); dp Pa, rho kg/m**3, v m/s.
   function Euler (Dp, Rho, V : Real) return Result
   is (Compute
         ([Dp, Rho, V], +Dp, [Rho, V, V], [+"dp", +"rho", +"v"], [F, P, P]));
   --  Measured forms: same names, one Measured per input in plain order.
   --  Corr defaults to independent inputs. Plain calls do not change.
   function Reynolds
     (Rho, V, L, Mu : Measured;
      Corr : Correlation_Matrix := Independent)
      return Measured_Result
   is (Propagate
         ([Rho, V, L, Mu],
          [2, 2, 2, -2],
          [+"rho", +"v", +"l", +"mu"],
          [P, N, P, P],
          Reynolds (Rho.Value, V.Value, L.Value, Mu.Value),
          Corr));

   function Reynolds_Kinematic
     (V, L, Nu : Measured;
      Corr : Correlation_Matrix := Independent)
      return Measured_Result
   is (Propagate
         ([V, L, Nu],
          [2, 2, -2],
          [+"v", +"l", +"nu"],
          [N, P, P],
          Reynolds_Kinematic (V.Value, L.Value, Nu.Value),
          Corr));

   function Mach
     (V, C : Measured;
      Corr : Correlation_Matrix := Independent)
      return Measured_Result
   is (Propagate
         ([V, C],
          [2, -2],
          [+"v", +"c"],
          [N, P],
          Mach (V.Value, C.Value),
          Corr));

   function Froude
     (V, G, L : Measured;
      Corr : Correlation_Matrix := Independent)
      return Measured_Result
   is (Propagate
         ([V, G, L],
          [2, -1, -1],
          [+"v", +"g", +"l"],
          [N, P, P],
          Froude (V.Value, G.Value, L.Value),
          Corr));

   function Euler
     (Dp, Rho, V : Measured;
      Corr : Correlation_Matrix := Independent)
      return Measured_Result
   is (Propagate
         ([Dp, Rho, V],
          [2, -2, -4],
          [+"dp", +"rho", +"v"],
          [F, P, P],
          Euler (Dp.Value, Rho.Value, V.Value),
          Corr));

end Ricemath_Dimensional.Flow;
