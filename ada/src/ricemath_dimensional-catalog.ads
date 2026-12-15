--  Immutable definitions from src/catalog.rs. No property data or conversions.

package Ricemath_Dimensional.Catalog
  with SPARK_Mode => On
is
   type Number_Array is array (Positive range <>) of aliased Number;
   type Catalog_Access is access constant Number_Array;
   type Number_Access is access constant Number;
   type Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Number_Access;

         when False =>
            Fault : Error;
      end case;
   end record;
   --  All 23 definitions of prod(name**(exponent/denominator)).
   --  Dimensions specify coherent units. No inputs, units or errors apply.
   function Catalog return Catalog_Access;
   --  Exact symbol lookup, with case and spaces preserved. No input units.
   --  The result defines prod(name**(exponent/denominator)).
   --  Unknown symbols give Invalid_Input, name symbol.
   function Find (Symbol : String) return Result;
private
   function F (Name : String; Power : Integer; Dim : Dimension) return Factor
   is (To_Text (Name), Dim, Power)
   with Pre => Name'Length <= Max_Text;
   type Factor_List is array (Positive range <>) of Factor;
   Empty_Factor : constant Factor :=
     (Name => To_Text (""), Dim => Dimensionless, Exponent => 0);
   function Make
     (Symbol, Name, Func, Formula : String;
      Den                         : Integer;
      Factors                     : Factor_List) return Number
   is (To_Text (Symbol),
       To_Text (Name),
       To_Text (Func),
       To_Text (Formula),
       Den,
       Factors'Length,
       [for I in 1 .. Max_Factors =>
          (if I <= Factors'Length then Factors (I) else Empty_Factor)])
   with
     Pre =>
       Symbol'Length <= Max_Text
       and then Name'Length <= Max_Text
       and then Func'Length <= Max_Text
       and then Formula'Length <= Max_Text
       and then Factors'First = 1
       and then Factors'Length <= Max_Factors;
   function "**" (Item : Factor; Power : Integer) return Factor
   is (Item.Name, Item.Dim, Power);
   Rho_F : constant Factor := F ("rho", 1, Density);
   V_F : constant Factor := F ("v", 1, Speed);
   L_F : constant Factor := F ("l", 1, Length);
   Mu_F : constant Factor := F ("mu", 1, Dynamic_Viscosity);
   C_F : constant Factor := F ("c", 1, Speed);
   G_F : constant Factor := F ("g", 1, Acceleration);
   Dp_F : constant Factor := F ("dp", 1, Pressure);
   F_F : constant Factor := F ("f", 1, Frequency);
   Lambda_F : constant Factor := F ("lambda", 1, Length);
   Sigma_F : constant Factor := F ("sigma", 1, Surface_Tension);
   Drho_F : constant Factor := F ("drho", 1, Density);
   Nu_F : constant Factor := F ("nu", 1, Diffusivity);
   D_F : constant Factor := F ("d", 1, Diffusivity);
   Hm_F : constant Factor := F ("hm", 1, Speed);
   Alpha_F : constant Factor := F ("alpha", 1, Diffusivity);
   Cp_F : constant Factor := F ("cp", 1, Specific_Heat);
   K_F : constant Factor := F ("k", 1, Thermal_Conductivity);
   H_F : constant Factor := F ("h", 1, Heat_Transfer_Coefficient);
   T_F : constant Factor := F ("t", 1, Time);
   Beta_F : constant Factor := F ("beta", 1, Expansion_Coefficient);
   Dt_F : constant Factor := F ("dt", 1, Temperature);
   Numbers      : aliased constant Number_Array :=
     [Make
        ("Re",
         "Reynolds number",
         "reynolds",
         "rho v l / mu",
         1,
         [Rho_F,
          V_F,
          L_F,
          (Mu_F ** -1)]),
      Make
        ("Ma",
         "Mach number",
         "mach",
         "v / c",
         1,
         [V_F, (C_F ** -1)]),
      Make
        ("Fr",
         "Froude number",
         "froude",
         "v / sqrt(g l)",
         2,
         [(V_F ** 2), (G_F ** -1), (L_F ** -1)]),
      Make
        ("Eu",
         "Euler number",
         "euler",
         "dp / (rho v^2)",
         1,
         [Dp_F, (Rho_F ** -1), (V_F ** -2)]),
      Make
        ("Sr",
         "Strouhal number",
         "strouhal",
         "f l / v",
         1,
         [F_F, L_F, (V_F ** -1)]),
      Make
        ("Kn",
         "Knudsen number",
         "knudsen",
         "lambda / l",
         1,
         [Lambda_F, (L_F ** -1)]),
      Make
        ("We",
         "Weber number",
         "weber",
         "rho v^2 l / sigma",
         1,
         [Rho_F,
          (V_F ** 2),
          L_F,
          (Sigma_F ** -1)]),
      Make
        ("Ca",
         "capillary number",
         "capillary",
         "mu v / sigma",
         1,
         [Mu_F,
          V_F,
          (Sigma_F ** -1)]),
      Make
        ("Bo",
         "Bond number",
         "bond",
         "drho g l^2 / sigma",
         1,
         [Drho_F,
          G_F,
          (L_F ** 2),
          (Sigma_F ** -1)]),
      Make
        ("Sc",
         "Schmidt number",
         "schmidt",
         "nu / d",
         1,
         [Nu_F, (D_F ** -1)]),
      Make
        ("Sh",
         "Sherwood number",
         "sherwood",
         "hm l / d",
         1,
         [Hm_F, L_F, (D_F ** -1)]),
      Make
        ("Le",
         "Lewis number",
         "lewis",
         "alpha / d",
         1,
         [Alpha_F, (D_F ** -1)]),
      Make
        ("Pe_m",
         "mass transfer Peclet number",
         "mass_peclet",
         "v l / d",
         1,
         [V_F, L_F, (D_F ** -1)]),
      Make
        ("Pr",
         "Prandtl number",
         "prandtl",
         "cp mu / k",
         1,
         [Cp_F,
          Mu_F,
          (K_F ** -1)]),
      Make
        ("Nu",
         "Nusselt number",
         "nusselt",
         "h l / k",
         1,
         [H_F,
          L_F,
          (K_F ** -1)]),
      Make
        ("Bi",
         "Biot number",
         "biot",
         "h l / k",
         1,
         [H_F,
          L_F,
          (K_F ** -1)]),
      Make
        ("Pe",
         "heat transfer Peclet number",
         "peclet",
         "v l / alpha",
         1,
         [V_F,
          L_F,
          (Alpha_F ** -1)]),
      Make
        ("St",
         "Stanton number",
         "stanton",
         "h / (rho v cp)",
         1,
         [H_F,
          (Rho_F ** -1),
          (V_F ** -1),
          (Cp_F ** -1)]),
      Make
        ("Fo",
         "Fourier number",
         "fourier",
         "alpha t / l^2",
         1,
         [Alpha_F, T_F, (L_F ** -2)]),
      Make
        ("Gr",
         "Grashof number",
         "grashof",
         "g beta dt l^3 / nu^2",
         1,
         [G_F,
          Beta_F,
          Dt_F,
          (L_F ** 3),
          (Nu_F ** -2)]),
      Make
        ("Ra",
         "Rayleigh number",
         "rayleigh",
         "g beta dt l^3 / (nu alpha)",
         1,
         [G_F,
          Beta_F,
          Dt_F,
          (L_F ** 3),
          (Nu_F ** -1),
          (Alpha_F ** -1)]),
      Make
        ("Ri",
         "Richardson number",
         "richardson",
         "g beta dt l / v^2",
         1,
         [G_F,
          Beta_F,
          Dt_F,
          L_F,
          (V_F ** -2)]),
      Make
        ("Ec",
         "Eckert number",
         "eckert",
         "v^2 / (cp dt)",
         1,
         [(V_F ** 2),
          (Cp_F ** -1),
          (Dt_F ** -1)])];
   function Catalog return Catalog_Access
   is (Numbers'Access);
end Ricemath_Dimensional.Catalog;
