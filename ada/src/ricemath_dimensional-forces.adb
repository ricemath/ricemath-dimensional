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
         (Values'([Lambda, L]),
          Values'([Lambda]),
          Values'([L]),
          [+"lambda", +"l"],
          [P, P]));
   function Weber (Rho, V, L, Sigma : Real) return Result
   is (Compute
         (Values'([Rho, V, L, Sigma]),
          Values'([Rho, V, V, L]),
          Values'([Sigma]),
          [+"rho", +"v", +"l", +"sigma"],
          [P, N, P, P]));
   function Capillary (Mu, V, Sigma : Real) return Result
   is (Compute
         (Values'([Mu, V, Sigma]),
          Values'([Mu, V]),
          Values'([Sigma]),
          [+"mu", +"v", +"sigma"],
          [P, N, P]));
   function Bond (Drho, G, L, Sigma : Real) return Result
   is (Compute
         (Values'([Drho, G, L, Sigma]),
          Values'([Drho, G, L, L]),
          Values'([Sigma]),
          [+"drho", +"g", +"l", +"sigma"],
          [F, P, P, P]));
   function Archimedes (Rho, Drho, G, L, Mu : Real) return Result
   is (Compute
         (Values'([Rho, Drho, G, L, Mu]),
          Values'([Rho, Drho, G, L, L, L]),
          Values'([Mu, Mu]),
          [+"rho", +"drho", +"g", +"l", +"mu"],
          [P, F, P, P, P]));
   function Galilei (G, L, Nu : Real) return Result
   is (Compute
         (Values'([G, L, Nu]),
          Values'([G, L, L, L]),
          Values'([Nu, Nu]),
          [+"g", +"l", +"nu"],
          [P, P, P]));
   function Morton (G, Mu, Drho, Rho, Sigma : Real) return Result
   is (Compute
         (Values'([G, Mu, Drho, Rho, Sigma]),
          Values'([G, Mu, Mu, Mu, Mu, Drho]),
          Values'([Rho, Rho, Sigma, Sigma, Sigma]),
          [+"g", +"mu", +"drho", +"rho", +"sigma"],
          [P, N, F, P, P]));
   function Ohnesorge (Mu, Rho, Sigma, L : Real) return Result
   is (Compute
         (Values'([Mu, Rho, Sigma, L]),
          Values'([Mu, Mu]),
          Values'([Rho, Sigma, L]),
          [+"mu", +"rho", +"sigma", +"l"],
          [N, P, P, P],
          True));
   function Dean (Rho, V, D, Mu, Dc : Real) return Result
   is (Compute
         (Values'([Rho, V, D, Mu, Dc]),
          Values'([Rho, Rho, V, V, D, D, D]),
          Values'([Mu, Mu, Dc]),
          [+"rho", +"v", +"d", +"mu", +"dc"],
          [P, N, P, P, P],
          True));
   function Rossby (V, F, L : Real) return Result
   is (Compute
         (Values'([V, F, L]),
          Values'([V]),
          Values'([F, L]),
          [+"v", +"f", +"l"],
          [N, P, P]));
   function Ekman (Nu, F, L : Real) return Result
   is (Compute
         (Values'([Nu, F, L]),
          Values'([Nu]),
          Values'([F, L, L]),
          [+"nu", +"f", +"l"],
          [N, P, P]));
   function Cauchy (Rho, V, K_Bulk : Real) return Result
   is (Compute
         (Values'([Rho, V, K_Bulk]),
          Values'([Rho, V, V]),
          Values'([K_Bulk]),
          [+"rho", +"v", +"k_bulk"],
          [P, N, P]));
   function Stokes_Number (Tau, V, L : Real) return Result
   is (Compute
         (Values'([Tau, V, L]),
          Values'([Tau, V]),
          Values'([L]),
          [+"tau", +"v", +"l"],
          [N, N, P]));
   function Hartmann (B, L, Sigma_E, Mu : Real) return Result
   is (Compute
         (Values'([B, L, Sigma_E, Mu]),
          Values'([B, B, L, L, Sigma_E]),
          Values'([Mu]),
          [+"b", +"l", +"sigma_e", +"mu"],
          [N, P, N, P],
          True));
end Ricemath_Dimensional.Forces;
