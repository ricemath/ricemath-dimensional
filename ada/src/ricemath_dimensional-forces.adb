package body Ricemath_Dimensional.Forces
  with SPARK_Mode => Off  --  float arithmetic
is
   use Arithmetic;
   function "+" (S : String) return Text renames To_Text;
   function Strouhal (F, L, V : Real) return Result
   is (Compute
         ([F, L, V], [F, L], Values'([V]), [+"f", +"l", +"v"], [N, P, P]));
   function Knudsen (Lambda, L : Real) return Result
   is (Compute
         ([Lambda, L],
          Values'([Lambda]),
          Values'([L]),
          [+"lambda", +"l"],
          [P, P]));
   function Weber (Rho, V, L, Sigma : Real) return Result
   is (Compute
         ([Rho, V, L, Sigma],
          [Rho, V, V, L],
          Values'([Sigma]),
          [+"rho", +"v", +"l", +"sigma"],
          [P, N, P, P]));
   function Capillary (Mu, V, Sigma : Real) return Result
   is (Compute
         ([Mu, V, Sigma],
          [Mu, V],
          Values'([Sigma]),
          [+"mu", +"v", +"sigma"],
          [P, N, P]));
   function Bond (Drho, G, L, Sigma : Real) return Result
   is (Compute
         ([Drho, G, L, Sigma],
          [Drho, G, L, L],
          Values'([Sigma]),
          [+"drho", +"g", +"l", +"sigma"],
          [F, P, P, P]));
   function Archimedes (Rho, Drho, G, L, Mu : Real) return Result
   is (Compute
         ([Rho, Drho, G, L, Mu],
          [Rho, Drho, G, L, L, L],
          [Mu, Mu],
          [+"rho", +"drho", +"g", +"l", +"mu"],
          [P, F, P, P, P]));
   function Galilei (G, L, Nu : Real) return Result
   is (Compute
         ([G, L, Nu],
          [G, L, L, L],
          [Nu, Nu],
          [+"g", +"l", +"nu"],
          [P, P, P]));
   function Morton (G, Mu, Drho, Rho, Sigma : Real) return Result
   is (Compute
         ([G, Mu, Drho, Rho, Sigma],
          [G, Mu, Mu, Mu, Mu, Drho],
          [Rho, Rho, Sigma, Sigma, Sigma],
          [+"g", +"mu", +"drho", +"rho", +"sigma"],
          [P, N, F, P, P]));
   function Ohnesorge (Mu, Rho, Sigma, L : Real) return Result
   is (Compute
         ([Mu, Rho, Sigma, L],
          [Mu, Mu],
          [Rho, Sigma, L],
          [+"mu", +"rho", +"sigma", +"l"],
          [N, P, P, P],
          True));
   function Dean (Rho, V, D, Mu, Dc : Real) return Result
   is (Compute
         ([Rho, V, D, Mu, Dc],
          [Rho, Rho, V, V, D, D, D],
          [Mu, Mu, Dc],
          [+"rho", +"v", +"d", +"mu", +"dc"],
          [P, N, P, P, P],
          True));
   function Rossby (V, F, L : Real) return Result
   is (Compute
         ([V, F, L],
          Values'([V]),
          [F, L],
          [+"v", +"f", +"l"],
          [N, P, P]));
   function Ekman (Nu, F, L : Real) return Result
   is (Compute
         ([Nu, F, L],
          Values'([Nu]),
          [F, L, L],
          [+"nu", +"f", +"l"],
          [N, P, P]));
   function Cauchy (Rho, V, K_Bulk : Real) return Result
   is (Compute
         ([Rho, V, K_Bulk],
          [Rho, V, V],
          Values'([K_Bulk]),
          [+"rho", +"v", +"k_bulk"],
          [P, N, P]));
   function Stokes_Number (Tau, V, L : Real) return Result
   is (Compute
         ([Tau, V, L],
          [Tau, V],
          Values'([L]),
          [+"tau", +"v", +"l"],
          [N, N, P]));
   function Hartmann (B, L, Sigma_E, Mu : Real) return Result
   is (Compute
         ([B, L, Sigma_E, Mu],
          [B, B, L, L, Sigma_E],
          Values'([Mu]),
          [+"b", +"l", +"sigma_e", +"mu"],
          [N, P, N, P],
          True));
end Ricemath_Dimensional.Forces;
