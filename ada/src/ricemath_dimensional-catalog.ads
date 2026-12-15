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
   --  23 dimensionless products; coherent units, no inputs or errors.
   function Catalog return Catalog_Access;
   --  Exact symbol lookup; no units. Unknown: Invalid_Input, name symbol.
   function Find (Symbol : String) return Result;
private
   type Factor_List is array (Positive range <>) of Factor;
   Empty_Factor : constant Factor := (others => <>);
   function Make
     (Symbol, Name, Func, Formula : String; Den : Integer := 1) return Number
   is (To_Text (Symbol),
       To_Text (Name),
       To_Text (Func),
       To_Text (Formula),
       Den,
       0,
       [others => Empty_Factor])
   with
     Pre =>
       Symbol'Length <= Max_Text
       and then Name'Length <= Max_Text
       and then Func'Length <= Max_Text
       and then Formula'Length <= Max_Text;
   function "&" (Info : Number; Factors : Factor_List) return Number
   is (Info
       with delta
         Factor_Count => Factors'Length,
         Factors      =>
           [for I in 1 .. Max_Factors =>
              (if I <= Factors'Length then Factors (I) else Empty_Factor)])
   with Pre => Factors'First = 1 and then Factors'Length <= Max_Factors;
   function "**" (Item : Factor; Power : Integer) return Factor
   is (Item.Name, Item.Dim, Power);
   function "-" (Item : Factor) return Factor
   is (Item**(-1));
   Rho_F        : constant Factor := (To_Text ("rho"), Density, 1);
   V_F          : constant Factor := (To_Text ("v"), Speed, 1);
   L_F          : constant Factor := (To_Text ("l"), Length, 1);
   Mu_F         : constant Factor := (To_Text ("mu"), Dynamic_Viscosity, 1);
   C_F          : constant Factor := (To_Text ("c"), Speed, 1);
   G_F          : constant Factor := (To_Text ("g"), Acceleration, 1);
   Dp_F         : constant Factor := (To_Text ("dp"), Pressure, 1);
   F_F          : constant Factor := (To_Text ("f"), Frequency, 1);
   Lambda_F     : constant Factor := (To_Text ("lambda"), Length, 1);
   Sigma_F      : constant Factor := (To_Text ("sigma"), Surface_Tension, 1);
   Drho_F       : constant Factor := (To_Text ("drho"), Density, 1);
   Nu_F         : constant Factor := (To_Text ("nu"), Diffusivity, 1);
   D_F          : constant Factor := (To_Text ("d"), Diffusivity, 1);
   Hm_F         : constant Factor := (To_Text ("hm"), Speed, 1);
   Alpha_F      : constant Factor := (To_Text ("alpha"), Diffusivity, 1);
   Cp_F         : constant Factor := (To_Text ("cp"), Specific_Heat, 1);
   K_F          : constant Factor := (To_Text ("k"), Thermal_Conductivity, 1);
   H_F          : constant Factor :=
     (To_Text ("h"), Heat_Transfer_Coefficient, 1);
   T_F          : constant Factor := (To_Text ("t"), Time, 1);
   Beta_F       : constant Factor :=
     (To_Text ("beta"), Expansion_Coefficient, 1);
   Dt_F         : constant Factor := (To_Text ("dt"), Temperature, 1);
   Numbers      : aliased constant Number_Array :=
     [Make ("Re", "Reynolds number", "reynolds", "rho v l / mu")
      & [Rho_F, V_F, L_F, -Mu_F],
      Make ("Ma", "Mach number", "mach", "v / c") & [V_F, -C_F],
      Make ("Fr", "Froude number", "froude", "v / sqrt(g l)", 2)
      & [(V_F**2), -G_F, -L_F],
      Make ("Eu", "Euler number", "euler", "dp / (rho v^2)")
      & [Dp_F, -Rho_F, (V_F**(-2))],
      Make ("Sr", "Strouhal number", "strouhal", "f l / v") & [F_F, L_F, -V_F],
      Make ("Kn", "Knudsen number", "knudsen", "lambda / l")
      & [Lambda_F, -L_F],
      Make ("We", "Weber number", "weber", "rho v^2 l / sigma")
      & [Rho_F, (V_F**2), L_F, -Sigma_F],
      Make ("Ca", "capillary number", "capillary", "mu v / sigma")
      & [Mu_F, V_F, -Sigma_F],
      Make ("Bo", "Bond number", "bond", "drho g l^2 / sigma")
      & [Drho_F, G_F, (L_F**2), -Sigma_F],
      Make ("Sc", "Schmidt number", "schmidt", "nu / d") & [Nu_F, -D_F],
      Make ("Sh", "Sherwood number", "sherwood", "hm l / d")
      & [Hm_F, L_F, -D_F],
      Make ("Le", "Lewis number", "lewis", "alpha / d") & [Alpha_F, -D_F],
      Make ("Pe_m", "mass transfer Peclet number", "mass_peclet", "v l / d")
      & [V_F, L_F, -D_F],
      Make ("Pr", "Prandtl number", "prandtl", "cp mu / k")
      & [Cp_F, Mu_F, -K_F],
      Make ("Nu", "Nusselt number", "nusselt", "h l / k") & [H_F, L_F, -K_F],
      Make ("Bi", "Biot number", "biot", "h l / k") & [H_F, L_F, -K_F],
      Make ("Pe", "heat transfer Peclet number", "peclet", "v l / alpha")
      & [V_F, L_F, -Alpha_F],
      Make ("St", "Stanton number", "stanton", "h / (rho v cp)")
      & [H_F, -Rho_F, -V_F, -Cp_F],
      Make ("Fo", "Fourier number", "fourier", "alpha t / l^2")
      & [Alpha_F, T_F, (L_F**(-2))],
      Make ("Gr", "Grashof number", "grashof", "g beta dt l^3 / nu^2")
      & [G_F, Beta_F, Dt_F, (L_F**3), (Nu_F**(-2))],
      Make ("Ra", "Rayleigh number", "rayleigh", "g beta dt l^3 / (nu alpha)")
      & [G_F, Beta_F, Dt_F, (L_F**3), -Nu_F, -Alpha_F],
      Make ("Ri", "Richardson number", "richardson", "g beta dt l / v^2")
      & [G_F, Beta_F, Dt_F, L_F, (V_F**(-2))],
      Make ("Ec", "Eckert number", "eckert", "v^2 / (cp dt)")
      & [(V_F**2), -Cp_F, -Dt_F]];
   function Catalog return Catalog_Access
   is (Numbers'Access);
end Ricemath_Dimensional.Catalog;
