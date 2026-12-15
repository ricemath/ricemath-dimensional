with Ricemath_Dimensional.Scaled;

generic
   type Real is digits <>;
package Ricemath_Dimensional.Forces with
    SPARK_Mode => Off  --  float arithmetic
is
   package Arithmetic is new Ricemath_Dimensional.Scaled (Real);
   subtype Result is Arithmetic.Result;
   --  Use coherent units. Each result is dimensionless.
   --  Rules: P finite > 0; N finite >= 0; F finite, with either sign.
   --  All functions check inputs in signature order before arithmetic.
   --  Invalid_Input gives the first invalid name and its rule text.
   --  No_Value means result overflow in Real. No unit conversion occurs.
   --  Strouhal = (f * l) / v.
   --  SI: f Hz, l m, v m/s.
   --  Rules: f N, l P, v P.
   --  P finite > 0; N finite >= 0. Invalid_Input and No_Value as above.
   function Strouhal (F, L, V : Real) return Result;
   --  Knudsen = (lambda) / (l).
   --  SI: lambda and l m.
   --  Rules: lambda P, l P.
   function Knudsen (Lambda, L : Real) return Result;
   --  Weber = (rho * v * v * l) / (sigma).
   --  SI: rho kg/m**3, v m/s, l m, sigma N/m.
   --  Rules: rho P, v N, l P, sigma P.
   function Weber (Rho, V, L, Sigma : Real) return Result;
   --  Capillary = (mu * v) / (sigma).
   --  SI: mu Pa s, v m/s, sigma N/m.
   --  Rules: mu P, v N, sigma P.
   function Capillary (Mu, V, Sigma : Real) return Result;
   --  Bond = (drho * g * l * l) / (sigma).
   --  SI: drho kg/m**3, g m/s**2, l m, sigma N/m.
   --  Rules: drho F, g P, l P, sigma P.
   function Bond (Drho, G, L, Sigma : Real) return Result;
   --  Archimedes = (rho * drho * g * l * l * l) / (mu * mu).
   --  SI: rho and drho kg/m**3, g m/s**2, l m, mu Pa s.
   --  Rules: rho P, drho F, g P, l P, mu P.
   function Archimedes (Rho, Drho, G, L, Mu : Real) return Result;
   --  Galilei = (g * l * l * l) / (nu * nu).
   --  SI: g m/s**2, l m, nu m**2/s.
   --  Rules: g P, l P, nu P.
   function Galilei (G, L, Nu : Real) return Result;
   --  Morton = (g * mu * mu * mu * mu * drho) / (rho * rho * sigma * sigma *
   --  sigma).
   --  SI: g m/s**2, mu Pa s, drho and rho kg/m**3, sigma N/m.
   --  Rules: g P, mu N, drho F, rho P, sigma P.
   function Morton (G, Mu, Drho, Rho, Sigma : Real) return Result;
   --  Ohnesorge = sqrt((mu * mu) / (rho * sigma * l)).
   --  SI: mu Pa s, rho kg/m**3, sigma N/m, l m.
   --  Rules: mu N, rho P, sigma P, l P.
   function Ohnesorge (Mu, Rho, Sigma, L : Real) return Result;
   --  Dean = sqrt((rho * rho * v * v * d * d * d) / (mu * mu * dc)).
   --  SI: rho kg/m**3, v m/s, d and dc m, mu Pa s.
   --  Rules: rho P, v N, d P, mu P, dc P.
   function Dean (Rho, V, D, Mu, Dc : Real) return Result;
   --  Rossby = (v) / (f * l).
   --  SI: v m/s, f s**(-1), l m.
   --  Rules: v N, f P, l P.
   function Rossby (V, F, L : Real) return Result;
   --  Ekman = (nu) / (f * l * l).
   --  SI: nu m**2/s, f s**(-1), l m.
   --  Rules: nu N, f P, l P.
   function Ekman (Nu, F, L : Real) return Result;
   --  Cauchy = (rho * v * v) / (k_bulk).
   --  SI: rho kg/m**3, v m/s, k_bulk Pa.
   --  Rules: rho P, v N, k_bulk P.
   function Cauchy (Rho, V, K_Bulk : Real) return Result;
   --  Stokes_Number = (tau * v) / (l).
   --  SI: tau s, v m/s, l m.
   --  Rules: tau N, v N, l P.
   function Stokes_Number (Tau, V, L : Real) return Result;
   --  Hartmann = sqrt((b * b * l * l * sigma_e) / (mu)).
   --  SI: b tesla, l m, sigma_e S/m, mu Pa s.
   --  Rules: b N, l P, sigma_e N, mu P.
   function Hartmann (B, L, Sigma_E, Mu : Real) return Result;
end Ricemath_Dimensional.Forces;
