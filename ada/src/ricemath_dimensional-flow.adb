package body Ricemath_Dimensional.Flow
  with SPARK_Mode => Off  --  float arithmetic
is
   use Arithmetic;
   function "+" (S : String) return Text renames To_Text;
   function Reynolds (Rho, V, L, Mu : Real) return Result
   is (Compute
         ([Rho, V, L, Mu],
          [Rho, V, L],
          Values'([Mu]),
          [+"rho", +"v", +"l", +"mu"],
          [P, N, P, P]));
   function Reynolds_Kinematic (V, L, Nu : Real) return Result
   is (Compute
         ([V, L, Nu],
          [V, L],
          Values'([Nu]),
          [+"v", +"l", +"nu"],
          [N, P, P]));
   function Mach (V, C : Real) return Result
   is (Compute
         ([V, C], Values'([V]), Values'([C]), [+"v", +"c"], [N, P]));
   function Froude (V, G, L : Real) return Result
   is (Compute
         ([V, G, L],
          [V, V],
          [G, L],
          [+"v", +"g", +"l"],
          [N, P, P],
          True));
   function Euler (Dp, Rho, V : Real) return Result
   is (Compute
         ([Dp, Rho, V],
          Values'([Dp]),
          [Rho, V, V],
          [+"dp", +"rho", +"v"],
          [F, P, P]));
end Ricemath_Dimensional.Flow;
