with Ricemath_Dimensional.Convection;

generic
   type Real is digits <>;
package Ricemath_Dimensional.Forces with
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
   --  Dimensionless results in coherent SI units. Inputs are checked in order.
   --  Invalid_Input: first failed P (> 0), N (>= 0), or F (any sign) rule.
   --  All inputs finite; No_Value: overflow. Rules follow argument order.
   --  Sr = f l / v; f Hz, l m, v m/s.
   function Strouhal (F, L, V : Real) return Result
   is (Compute ([F, L, V], [F, L], +V, [+"f", +"l", +"v"], [N, P, P]));
   --  Kn = lambda / l; lambda and l m.
   function Knudsen (Lambda, L : Real) return Result
   is (Compute ([Lambda, L], +Lambda, +L, [+"lambda", +"l"], [P, P]));
   --  We = rho v**2 l / sigma; rho kg/m**3, v m/s, l m, sigma N/m.
   function Weber (Rho, V, L, Sigma : Real) return Result
   is (Compute
         ([Rho, V, L, Sigma],
          [Rho, V, V, L],
          +Sigma,
          [+"rho", +"v", +"l", +"sigma"],
          [P, N, P, P]));
   --  Ca = mu v / sigma; mu Pa s, v m/s, sigma N/m.
   function Capillary (Mu, V, Sigma : Real) return Result
   is (Compute
         ([Mu, V, Sigma],
          [Mu, V],
          +Sigma,
          [+"mu", +"v", +"sigma"],
          [P, N, P]));
   --  Bo = drho g l**2 / sigma; drho kg/m**3, g m/s**2, l m, sigma N/m.
   function Bond (Drho, G, L, Sigma : Real) return Result
   is (Compute
         ([Drho, G, L, Sigma],
          [Drho, G, L, L],
          +Sigma,
          [+"drho", +"g", +"l", +"sigma"],
          [F, P, P, P]));
   --  Ar = rho drho g l**3 / mu**2; rho, drho kg/m**3, g m/s**2,
   --  l m, mu Pa s.
   function Archimedes (Rho, Drho, G, L, Mu : Real) return Result
   is (Compute
         ([Rho, Drho, G, L, Mu],
          [Rho, Drho, G, L, L, L],
          [Mu, Mu],
          [+"rho", +"drho", +"g", +"l", +"mu"],
          [P, F, P, P, P]));
   --  Ga = g l**3 / nu**2; g m/s**2, l m, nu m**2/s.
   function Galilei (G, L, Nu : Real) return Result
   is (Compute
         ([G, L, Nu], [G, L, L, L], [Nu, Nu], [+"g", +"l", +"nu"], [P, P, P]));
   --  Mo = g mu**4 drho / (rho**2 sigma**3); g m/s**2, mu Pa s,
   --  drho and rho kg/m**3, sigma N/m.
   function Morton (G, Mu, Drho, Rho, Sigma : Real) return Result
   is (Compute
         ([G, Mu, Drho, Rho, Sigma],
          [G, Mu, Mu, Mu, Mu, Drho],
          [Rho, Rho, Sigma, Sigma, Sigma],
          [+"g", +"mu", +"drho", +"rho", +"sigma"],
          [P, N, F, P, P]));
   --  Oh = sqrt(mu mu / (rho sigma l)); mu Pa s, rho kg/m**3,
   --  sigma N/m, l m.
   function Ohnesorge (Mu, Rho, Sigma, L : Real) return Result
   is (Compute
         ([Mu, Rho, Sigma, L],
          [Mu, Mu],
          [Rho, Sigma, L],
          [+"mu", +"rho", +"sigma", +"l"],
          [N, P, P, P],
          True));
   --  De = sqrt(rho**2 v**2 d**3 / (mu**2 dc)); rho kg/m**3,
   --  v m/s, d and dc m, mu Pa s.
   function Dean (Rho, V, D, Mu, Dc : Real) return Result
   is (Compute
         ([Rho, V, D, Mu, Dc],
          [Rho, Rho, V, V, D, D, D],
          [Mu, Mu, Dc],
          [+"rho", +"v", +"d", +"mu", +"dc"],
          [P, N, P, P, P],
          True));
   --  Ro = v / (f l); v m/s, f s**(-1), l m.
   function Rossby (V, F, L : Real) return Result
   is (Compute ([V, F, L], +V, [F, L], [+"v", +"f", +"l"], [N, P, P]));
   --  Ek = nu / (f l l); nu m**2/s, f s**(-1), l m.
   function Ekman (Nu, F, L : Real) return Result
   is (Compute ([Nu, F, L], +Nu, [F, L, L], [+"nu", +"f", +"l"], [N, P, P]));
   --  Ca = rho v v / k_bulk; rho kg/m**3, v m/s, k_bulk Pa.
   function Cauchy (Rho, V, K_Bulk : Real) return Result
   is (Compute
         ([Rho, V, K_Bulk],
          [Rho, V, V],
          +K_Bulk,
          [+"rho", +"v", +"k_bulk"],
          [P, N, P]));
   --  Stk = tau v / l; tau s, v m/s, l m.
   function Stokes_Number (Tau, V, L : Real) return Result
   is (Compute ([Tau, V, L], [Tau, V], +L, [+"tau", +"v", +"l"], [N, N, P]));
   --  Ha = sqrt(b b l l sigma_e / mu); b tesla, l m, sigma_e S/m,
   --  mu Pa s.
   function Hartmann (B, L, Sigma_E, Mu : Real) return Result
   is (Compute
         ([B, L, Sigma_E, Mu],
          [B, B, L, L, Sigma_E],
          +Mu,
          [+"b", +"l", +"sigma_e", +"mu"],
          [N, P, N, P],
          True));
   --  Measured forms: same names, one Measured per input in plain order.
   --  Corr defaults to independent inputs. Plain calls do not change.
   function Strouhal
     (F, L, V : Measured;
      Corr : Correlation_Matrix := Independent)
      return Measured_Result
   is (Propagate
         ([F, L, V],
          [2, 2, -2],
          [+"f", +"l", +"v"],
          [N, P, P],
          Strouhal (F.Value, L.Value, V.Value),
          Corr));

   function Knudsen
     (Lambda, L : Measured;
      Corr : Correlation_Matrix := Independent)
      return Measured_Result
   is (Propagate
         ([Lambda, L],
          [2, -2],
          [+"lambda", +"l"],
          [P, P],
          Knudsen (Lambda.Value, L.Value),
          Corr));

   function Weber
     (Rho, V, L, Sigma : Measured;
      Corr : Correlation_Matrix := Independent)
      return Measured_Result
   is (Propagate
         ([Rho, V, L, Sigma],
          [2, 4, 2, -2],
          [+"rho", +"v", +"l", +"sigma"],
          [P, N, P, P],
          Weber (Rho.Value, V.Value, L.Value, Sigma.Value),
          Corr));

   function Capillary
     (Mu, V, Sigma : Measured;
      Corr : Correlation_Matrix := Independent)
      return Measured_Result
   is (Propagate
         ([Mu, V, Sigma],
          [2, 2, -2],
          [+"mu", +"v", +"sigma"],
          [P, N, P],
          Capillary (Mu.Value, V.Value, Sigma.Value),
          Corr));

   function Bond
     (Drho, G, L, Sigma : Measured;
      Corr : Correlation_Matrix := Independent)
      return Measured_Result
   is (Propagate
         ([Drho, G, L, Sigma],
          [2, 2, 4, -2],
          [+"drho", +"g", +"l", +"sigma"],
          [F, P, P, P],
          Bond (Drho.Value, G.Value, L.Value, Sigma.Value),
          Corr));

   function Archimedes
     (Rho, Drho, G, L, Mu : Measured;
      Corr : Correlation_Matrix := Independent)
      return Measured_Result
   is (Propagate
         ([Rho, Drho, G, L, Mu],
          [2, 2, 2, 6, -4],
          [+"rho", +"drho", +"g", +"l", +"mu"],
          [P, F, P, P, P],
          Archimedes (Rho.Value, Drho.Value, G.Value, L.Value, Mu.Value),
          Corr));

   function Galilei
     (G, L, Nu : Measured;
      Corr : Correlation_Matrix := Independent)
      return Measured_Result
   is (Propagate
         ([G, L, Nu],
          [2, 6, -4],
          [+"g", +"l", +"nu"],
          [P, P, P],
          Galilei (G.Value, L.Value, Nu.Value),
          Corr));

   function Morton
     (G, Mu, Drho, Rho, Sigma : Measured;
      Corr : Correlation_Matrix := Independent)
      return Measured_Result
   is (Propagate
         ([G, Mu, Drho, Rho, Sigma],
          [2, 8, 2, -4, -6],
          [+"g", +"mu", +"drho", +"rho", +"sigma"],
          [P, N, F, P, P],
          Morton (G.Value, Mu.Value, Drho.Value, Rho.Value, Sigma.Value),
          Corr));

   function Ohnesorge
     (Mu, Rho, Sigma, L : Measured;
      Corr : Correlation_Matrix := Independent)
      return Measured_Result
   is (Propagate
         ([Mu, Rho, Sigma, L],
          [2, -1, -1, -1],
          [+"mu", +"rho", +"sigma", +"l"],
          [N, P, P, P],
          Ohnesorge (Mu.Value, Rho.Value, Sigma.Value, L.Value),
          Corr));

   function Dean
     (Rho, V, D, Mu, Dc : Measured;
      Corr : Correlation_Matrix := Independent)
      return Measured_Result
   is (Propagate
         ([Rho, V, D, Mu, Dc],
          [2, 2, 3, -2, -1],
          [+"rho", +"v", +"d", +"mu", +"dc"],
          [P, N, P, P, P],
          Dean (Rho.Value, V.Value, D.Value, Mu.Value, Dc.Value),
          Corr));

   function Rossby
     (V, F, L : Measured;
      Corr : Correlation_Matrix := Independent)
      return Measured_Result
   is (Propagate
         ([V, F, L],
          [2, -2, -2],
          [+"v", +"f", +"l"],
          [N, P, P],
          Rossby (V.Value, F.Value, L.Value),
          Corr));

   function Ekman
     (Nu, F, L : Measured;
      Corr : Correlation_Matrix := Independent)
      return Measured_Result
   is (Propagate
         ([Nu, F, L],
          [2, -2, -4],
          [+"nu", +"f", +"l"],
          [N, P, P],
          Ekman (Nu.Value, F.Value, L.Value),
          Corr));

   function Cauchy
     (Rho, V, K_Bulk : Measured;
      Corr : Correlation_Matrix := Independent)
      return Measured_Result
   is (Propagate
         ([Rho, V, K_Bulk],
          [2, 4, -2],
          [+"rho", +"v", +"k_bulk"],
          [P, N, P],
          Cauchy (Rho.Value, V.Value, K_Bulk.Value),
          Corr));

   function Stokes_Number
     (Tau, V, L : Measured;
      Corr : Correlation_Matrix := Independent)
      return Measured_Result
   is (Propagate
         ([Tau, V, L],
          [2, 2, -2],
          [+"tau", +"v", +"l"],
          [N, N, P],
          Stokes_Number (Tau.Value, V.Value, L.Value),
          Corr));

   function Hartmann
     (B, L, Sigma_E, Mu : Measured;
      Corr : Correlation_Matrix := Independent)
      return Measured_Result
   is (Propagate
         ([B, L, Sigma_E, Mu],
          [2, 2, 1, -1],
          [+"b", +"l", +"sigma_e", +"mu"],
          [N, P, N, P],
          Hartmann (B.Value, L.Value, Sigma_E.Value, Mu.Value),
          Corr));

end Ricemath_Dimensional.Forces;
