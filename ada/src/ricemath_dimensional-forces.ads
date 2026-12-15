with Ricemath_Dimensional.Scaled;

generic
   type Real is digits <>;
package Ricemath_Dimensional.Forces with
    SPARK_Mode => Off  --  float arithmetic
is
   package Arithmetic is new Ricemath_Dimensional.Scaled (Real);
   subtype Result is Arithmetic.Result;
   use Arithmetic;
   function "+" (S : String) return Text renames To_Text;
   function "+" (X : Real) return Values
   is ([X]);
   --  Dimensionless results in coherent SI units. Inputs are checked in order.
   --  Invalid_Input: first failed rule (P finite > 0; N finite >= 0; F finite).
   --  No_Value: result overflow. The rule arrays below follow argument order.
   --  Strouhal = (f * l) / v.
   --  SI: f Hz, l m, v m/s.
   function Strouhal (F, L, V : Real) return Result
   is (Compute ([F, L, V], [F, L], +V, [+"f", +"l", +"v"], [N, P, P]));
   --  Knudsen = (lambda) / (l).
   --  SI: lambda and l m.
   function Knudsen (Lambda, L : Real) return Result
   is (Compute ([Lambda, L], +Lambda, +L, [+"lambda", +"l"], [P, P]));
   --  Weber = (rho * v * v * l) / (sigma).
   --  SI: rho kg/m**3, v m/s, l m, sigma N/m.
   function Weber (Rho, V, L, Sigma : Real) return Result
   is (Compute
         ([Rho, V, L, Sigma],
          [Rho, V, V, L],
          +Sigma,
          [+"rho", +"v", +"l", +"sigma"],
          [P, N, P, P]));
   --  Capillary = (mu * v) / (sigma).
   --  SI: mu Pa s, v m/s, sigma N/m.
   function Capillary (Mu, V, Sigma : Real) return Result
   is (Compute
         ([Mu, V, Sigma],
          [Mu, V],
          +Sigma,
          [+"mu", +"v", +"sigma"],
          [P, N, P]));
   --  Bond = (drho * g * l * l) / (sigma).
   --  SI: drho kg/m**3, g m/s**2, l m, sigma N/m.
   function Bond (Drho, G, L, Sigma : Real) return Result
   is (Compute
         ([Drho, G, L, Sigma],
          [Drho, G, L, L],
          +Sigma,
          [+"drho", +"g", +"l", +"sigma"],
          [F, P, P, P]));
   --  Archimedes = (rho * drho * g * l * l * l) / (mu * mu).
   --  SI: rho and drho kg/m**3, g m/s**2, l m, mu Pa s.
   function Archimedes (Rho, Drho, G, L, Mu : Real) return Result
   is (Compute
         ([Rho, Drho, G, L, Mu],
          [Rho, Drho, G, L, L, L],
          [Mu, Mu],
          [+"rho", +"drho", +"g", +"l", +"mu"],
          [P, F, P, P, P]));
   --  Galilei = (g * l * l * l) / (nu * nu).
   --  SI: g m/s**2, l m, nu m**2/s.
   function Galilei (G, L, Nu : Real) return Result
   is (Compute
         ([G, L, Nu], [G, L, L, L], [Nu, Nu], [+"g", +"l", +"nu"], [P, P, P]));
   --  Morton = (g * mu * mu * mu * mu * drho) / (rho * rho * sigma *
   -- sigma *
   --  sigma).
   --  SI: g m/s**2, mu Pa s, drho and rho kg/m**3, sigma N/m.
   -- P, mu N, drho F, rho P, sigma P.
   function Morton (G, Mu, Drho, Rho, Sigma : Real) return Result
   is (Compute
         ([G, Mu, Drho, Rho, Sigma],
          [G, Mu, Mu, Mu, Mu, Drho],
          [Rho, Rho, Sigma, Sigma, Sigma],
          [+"g", +"mu", +"drho", +"rho", +"sigma"],
          [P, N, F, P, P]));
   --  Ohnesorge = sqrt((mu * mu) / (rho * sigma * l)).
   --  SI: mu Pa s, rho kg/m**3, sigma N/m, l m.
   -- sigma P, l P.
   function Ohnesorge (Mu, Rho, Sigma, L : Real) return Result
   is (Compute
         ([Mu, Rho, Sigma, L],
          [Mu, Mu],
          [Rho, Sigma, L],
          [+"mu", +"rho", +"sigma", +"l"],
          [N, P, P, P],
          True));
   --  Dean = sqrt((rho * rho * v * v * d * d * d) / (mu * mu * dc)).
   --  SI: rho kg/m**3, v m/s, d and dc m, mu Pa s.
   -- P, mu P, dc P.
   function Dean (Rho, V, D, Mu, Dc : Real) return Result
   is (Compute
         ([Rho, V, D, Mu, Dc],
          [Rho, Rho, V, V, D, D, D],
          [Mu, Mu, Dc],
          [+"rho", +"v", +"d", +"mu", +"dc"],
          [P, N, P, P, P],
          True));
   --  Rossby = (v) / (f * l).
   --  SI: v m/s, f s**(-1), l m.
   function Rossby (V, F, L : Real) return Result
   is (Compute ([V, F, L], +V, [F, L], [+"v", +"f", +"l"], [N, P, P]));
   --  Ekman = (nu) / (f * l * l).
   --  SI: nu m**2/s, f s**(-1), l m.
   function Ekman (Nu, F, L : Real) return Result
   is (Compute ([Nu, F, L], +Nu, [F, L, L], [+"nu", +"f", +"l"], [N, P, P]));
   --  Cauchy = (rho * v * v) / (k_bulk).
   --  SI: rho kg/m**3, v m/s, k_bulk Pa.
   function Cauchy (Rho, V, K_Bulk : Real) return Result
   is (Compute
         ([Rho, V, K_Bulk],
          [Rho, V, V],
          +K_Bulk,
          [+"rho", +"v", +"k_bulk"],
          [P, N, P]));
   --  Stokes_Number = (tau * v) / (l).
   --  SI: tau s, v m/s, l m.
   function Stokes_Number (Tau, V, L : Real) return Result
   is (Compute ([Tau, V, L], [Tau, V], +L, [+"tau", +"v", +"l"], [N, N, P]));
   --  Hartmann = sqrt((b * b * l * l * sigma_e) / (mu)).
   --  SI: b tesla, l m, sigma_e S/m, mu Pa s.
   -- N, mu P.
   function Hartmann (B, L, Sigma_E, Mu : Real) return Result
   is (Compute
         ([B, L, Sigma_E, Mu],
          [B, B, L, L, Sigma_E],
          +Mu,
          [+"b", +"l", +"sigma_e", +"mu"],
          [N, P, N, P],
          True));
end Ricemath_Dimensional.Forces;
