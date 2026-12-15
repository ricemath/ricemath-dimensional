with Ada.Characters.Handling;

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
   type Factor_Name is
     (Rho,
      V,
      L,
      Mu,
      C,
      G,
      Dp,
      F,
      Lambda,
      Sigma,
      Drho,
      Nu,
      D,
      Hm,
      Alpha,
      Cp,
      K,
      H,
      T,
      Beta,
      Dt);
   Dimensions   : constant array (Factor_Name) of Dimension :=
     [Density,
      Speed,
      Length,
      Dynamic_Viscosity,
      Speed,
      Acceleration,
      Pressure,
      Frequency,
      Length,
      Surface_Tension,
      Density,
      Diffusivity,
      Diffusivity,
      Speed,
      Diffusivity,
      Specific_Heat,
      Thermal_Conductivity,
      Heat_Transfer_Coefficient,
      Time,
      Expansion_Coefficient,
      Temperature];
   function "**" (Item : Factor_Name; Power : Integer) return Factor
   is (To_Text (Ada.Characters.Handling.To_Lower (Item'Image)),
       Dimensions (Item),
       Power);
   function "+" (Item : Factor_Name) return Factor
   is (Item**1);
   function "-" (Item : Factor_Name) return Factor
   is (Item**(-1));
   Numbers      : aliased constant Number_Array :=
     [Make ("Re", "Reynolds number", "reynolds", "rho v l / mu")
      & [+Rho, +V, +L, (Mu**(-1))],
      Make ("Ma", "Mach number", "mach", "v / c") & [+V, (C**(-1))],
      Make ("Fr", "Froude number", "froude", "v / sqrt(g l)", 2)
      & [(V**2), (G**(-1)), (L**(-1))],
      Make ("Eu", "Euler number", "euler", "dp / (rho v^2)")
      & [+Dp, (Rho**(-1)), (V**(-2))],
      Make ("Sr", "Strouhal number", "strouhal", "f l / v")
      & [+F, +L, (V**(-1))],
      Make ("Kn", "Knudsen number", "knudsen", "lambda / l")
      & [+Lambda, (L**(-1))],
      Make ("We", "Weber number", "weber", "rho v^2 l / sigma")
      & [+Rho, (V**2), +L, (Sigma**(-1))],
      Make ("Ca", "capillary number", "capillary", "mu v / sigma")
      & [+Mu, +V, (Sigma**(-1))],
      Make ("Bo", "Bond number", "bond", "drho g l^2 / sigma")
      & [+Drho, +G, (L**2), (Sigma**(-1))],
      Make ("Sc", "Schmidt number", "schmidt", "nu / d") & [+Nu, (D**(-1))],
      Make ("Sh", "Sherwood number", "sherwood", "hm l / d")
      & [+Hm, +L, (D**(-1))],
      Make ("Le", "Lewis number", "lewis", "alpha / d") & [+Alpha, (D**(-1))],
      Make ("Pe_m", "mass transfer Peclet number", "mass_peclet", "v l / d")
      & [+V, +L, (D**(-1))],
      Make ("Pr", "Prandtl number", "prandtl", "cp mu / k")
      & [+Cp, +Mu, (K**(-1))],
      Make ("Nu", "Nusselt number", "nusselt", "h l / k")
      & [+H, +L, (K**(-1))],
      Make ("Bi", "Biot number", "biot", "h l / k") & [+H, +L, (K**(-1))],
      Make ("Pe", "heat transfer Peclet number", "peclet", "v l / alpha")
      & [+V, +L, (Alpha**(-1))],
      Make ("St", "Stanton number", "stanton", "h / (rho v cp)")
      & [+H, (Rho**(-1)), (V**(-1)), (Cp**(-1))],
      Make ("Fo", "Fourier number", "fourier", "alpha t / l^2")
      & [+Alpha, +T, (L**(-2))],
      Make ("Gr", "Grashof number", "grashof", "g beta dt l^3 / nu^2")
      & [+G, +Beta, +Dt, (L**3), (Nu**(-2))],
      Make ("Ra", "Rayleigh number", "rayleigh", "g beta dt l^3 / (nu alpha)")
      & [+G, +Beta, +Dt, (L**3), (Nu**(-1)), (Alpha**(-1))],
      Make ("Ri", "Richardson number", "richardson", "g beta dt l / v^2")
      & [+G, +Beta, +Dt, +L, (V**(-2))],
      Make ("Ec", "Eckert number", "eckert", "v^2 / (cp dt)")
      & [(V**2), (Cp**(-1)), (Dt**(-1))]];
   function Catalog return Catalog_Access
   is (Numbers'Access);
end Ricemath_Dimensional.Catalog;
