with Ricemath_Dimensional.Convection;

generic
   type Real is digits <>;
package Ricemath_Dimensional.Heat with SPARK_Mode => Off  --  float arithmetic
is
   package Arithmetic is new Ricemath_Dimensional.Convection (Real);
   subtype Result is Arithmetic.Result;
   use Arithmetic;
   function "+" (S : String) return Text renames To_Text;
   function "+" (X : Real) return Values
   is ([X]);
   --  Port of src/heat.rs. Dimensionless results in coherent SI units.
   --  Inputs are checked in argument order. No_Value means overflow.
   --  Pr = cp mu / k; cp J/(kg K), mu Pa s, k W/(m K).
   --  Invalid_Input: first nonfinite input or cp, mu, k <= 0.
   function Prandtl (Cp, Mu, K : Real) return Result
   is (Compute ([Cp, Mu, K], [Cp, Mu], +K, [+"cp", +"mu", +"k"], [P, P, P]));
   --  Nu = h l / k; h W/(m**2 K), l m, k W/(m K).
   --  Invalid_Input: first nonfinite input or l, k <= 0 or h < 0.
   function Nusselt (H, L, K : Real) return Result
   is (Compute ([H, L, K], [H, L], +K, [+"h", +"l", +"k"], [N, P, P]));
   --  Bi = h l / k; units and errors as Nusselt.
   function Biot (H, L, K : Real) return Result
   is (Compute ([H, L, K], [H, L], +K, [+"h", +"l", +"k"], [N, P, P]));
   --  Pe = v l / alpha; v m/s, l m, alpha m**2/s.
   --  Invalid_Input: first nonfinite input or l, alpha <= 0 or v < 0.
   function Peclet (V, L, Alpha : Real) return Result
   is (Compute
         ([V, L, Alpha], [V, L], +Alpha, [+"v", +"l", +"alpha"], [N, P, P]));
   --  St = h / (rho v cp); h W/(m**2 K), rho kg/m**3, v m/s, cp J/(kg K).
   --  Invalid_Input: first nonfinite input or rho, v, cp <= 0 or h < 0.
   function Stanton (H, Rho, V, Cp : Real) return Result
   is (Compute
         ([H, Rho, V, Cp],
          +H,
          [Rho, V, Cp],
          [+"h", +"rho", +"v", +"cp"],
          [N, P, P, P]));
   --  Fo = alpha t / l**2; alpha m**2/s, t s, l m.
   --  Invalid_Input: first nonfinite input or alpha, l <= 0 or t < 0.
   function Fourier (Alpha, T, L : Real) return Result
   is (Compute
         ([Alpha, T, L],
          [Alpha, T],
          [L, L],
          [+"alpha", +"t", +"l"],
          [P, N, P]));
   --  Ja = cp dt / h_fg; cp J/(kg K), dt K, h_fg J/kg.
   --  Invalid_Input: first nonfinite input or cp, h_fg <= 0.
   function Jakob (Cp, Dt, H_Fg : Real) return Result
   is (Compute
         ([Cp, Dt, H_Fg],
          [Cp, Dt],
          +H_Fg,
          [+"cp", +"dt", +"h_fg"],
          [P, F, P]));
   --  Ste = cp dt / l_f; cp J/(kg K), dt K, l_f J/kg.
   --  Invalid_Input: first nonfinite input or cp, l_f <= 0.
   function Stefan (Cp, Dt, L_F : Real) return Result
   is (Compute
         ([Cp, Dt, L_F], [Cp, Dt], +L_F, [+"cp", +"dt", +"l_f"], [P, F, P]));
   --  Gz = v d**2 / (x alpha); v m/s, d m, x m, alpha m**2/s.
   --  Invalid_Input: first nonfinite input or d, x, alpha <= 0 or v < 0.
   function Graetz (V, D, X, Alpha : Real) return Result
   is (Compute
         ([V, D, X, Alpha],
          [V, D, D],
          [X, Alpha],
          [+"v", +"d", +"x", +"alpha"],
          [N, P, P, P]));
   --  Bo = q / (mass_flux h_fg); q W/m**2, mass_flux kg/(m**2 s), h_fg J/kg.
   --  Invalid_Input: first nonfinite input or mass_flux, h_fg <= 0 or q < 0.
   function Boiling (Q, Mass_Flux, H_Fg : Real) return Result
   is (Compute
         ([Q, Mass_Flux, H_Fg],
          +Q,
          [Mass_Flux, H_Fg],
          [+"q", +"mass_flux", +"h_fg"],
          [N, P, P]));
end Ricemath_Dimensional.Heat;
