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
   Numbers      : aliased constant Number_Array :=
     [Make
        ("Re",
         "Reynolds number",
         "reynolds",
         "rho v l / mu",
         1,
         [F ("rho", 1, Density),
          F ("v", 1, Speed),
          F ("l", 1, Length),
          F ("mu", -1, Dynamic_Viscosity)]),
      Make
        ("Ma",
         "Mach number",
         "mach",
         "v / c",
         1,
         [F ("v", 1, Speed), F ("c", -1, Speed)]),
      Make
        ("Fr",
         "Froude number",
         "froude",
         "v / sqrt(g l)",
         2,
         [F ("v", 2, Speed), F ("g", -1, Acceleration), F ("l", -1, Length)]),
      Make
        ("Eu",
         "Euler number",
         "euler",
         "dp / (rho v^2)",
         1,
         [F ("dp", 1, Pressure), F ("rho", -1, Density), F ("v", -2, Speed)]),
      Make
        ("Sr",
         "Strouhal number",
         "strouhal",
         "f l / v",
         1,
         [F ("f", 1, Frequency), F ("l", 1, Length), F ("v", -1, Speed)]),
      Make
        ("Kn",
         "Knudsen number",
         "knudsen",
         "lambda / l",
         1,
         [F ("lambda", 1, Length), F ("l", -1, Length)]),
      Make
        ("We",
         "Weber number",
         "weber",
         "rho v^2 l / sigma",
         1,
         [F ("rho", 1, Density),
          F ("v", 2, Speed),
          F ("l", 1, Length),
          F ("sigma", -1, Surface_Tension)]),
      Make
        ("Ca",
         "capillary number",
         "capillary",
         "mu v / sigma",
         1,
         [F ("mu", 1, Dynamic_Viscosity),
          F ("v", 1, Speed),
          F ("sigma", -1, Surface_Tension)]),
      Make
        ("Bo",
         "Bond number",
         "bond",
         "drho g l^2 / sigma",
         1,
         [F ("drho", 1, Density),
          F ("g", 1, Acceleration),
          F ("l", 2, Length),
          F ("sigma", -1, Surface_Tension)]),
      Make
        ("Sc",
         "Schmidt number",
         "schmidt",
         "nu / d",
         1,
         [F ("nu", 1, Diffusivity), F ("d", -1, Diffusivity)]),
      Make
        ("Sh",
         "Sherwood number",
         "sherwood",
         "hm l / d",
         1,
         [F ("hm", 1, Speed), F ("l", 1, Length), F ("d", -1, Diffusivity)]),
      Make
        ("Le",
         "Lewis number",
         "lewis",
         "alpha / d",
         1,
         [F ("alpha", 1, Diffusivity), F ("d", -1, Diffusivity)]),
      Make
        ("Pe_m",
         "mass transfer Peclet number",
         "mass_peclet",
         "v l / d",
         1,
         [F ("v", 1, Speed), F ("l", 1, Length), F ("d", -1, Diffusivity)]),
      Make
        ("Pr",
         "Prandtl number",
         "prandtl",
         "cp mu / k",
         1,
         [F ("cp", 1, Specific_Heat),
          F ("mu", 1, Dynamic_Viscosity),
          F ("k", -1, Thermal_Conductivity)]),
      Make
        ("Nu",
         "Nusselt number",
         "nusselt",
         "h l / k",
         1,
         [F ("h", 1, Heat_Transfer_Coefficient),
          F ("l", 1, Length),
          F ("k", -1, Thermal_Conductivity)]),
      Make
        ("Bi",
         "Biot number",
         "biot",
         "h l / k",
         1,
         [F ("h", 1, Heat_Transfer_Coefficient),
          F ("l", 1, Length),
          F ("k", -1, Thermal_Conductivity)]),
      Make
        ("Pe",
         "heat transfer Peclet number",
         "peclet",
         "v l / alpha",
         1,
         [F ("v", 1, Speed),
          F ("l", 1, Length),
          F ("alpha", -1, Diffusivity)]),
      Make
        ("St",
         "Stanton number",
         "stanton",
         "h / (rho v cp)",
         1,
         [F ("h", 1, Heat_Transfer_Coefficient),
          F ("rho", -1, Density),
          F ("v", -1, Speed),
          F ("cp", -1, Specific_Heat)]),
      Make
        ("Fo",
         "Fourier number",
         "fourier",
         "alpha t / l^2",
         1,
         [F ("alpha", 1, Diffusivity), F ("t", 1, Time), F ("l", -2, Length)]),
      Make
        ("Gr",
         "Grashof number",
         "grashof",
         "g beta dt l^3 / nu^2",
         1,
         [F ("g", 1, Acceleration),
          F ("beta", 1, Expansion_Coefficient),
          F ("dt", 1, Temperature),
          F ("l", 3, Length),
          F ("nu", -2, Diffusivity)]),
      Make
        ("Ra",
         "Rayleigh number",
         "rayleigh",
         "g beta dt l^3 / (nu alpha)",
         1,
         [F ("g", 1, Acceleration),
          F ("beta", 1, Expansion_Coefficient),
          F ("dt", 1, Temperature),
          F ("l", 3, Length),
          F ("nu", -1, Diffusivity),
          F ("alpha", -1, Diffusivity)]),
      Make
        ("Ri",
         "Richardson number",
         "richardson",
         "g beta dt l / v^2",
         1,
         [F ("g", 1, Acceleration),
          F ("beta", 1, Expansion_Coefficient),
          F ("dt", 1, Temperature),
          F ("l", 1, Length),
          F ("v", -2, Speed)]),
      Make
        ("Ec",
         "Eckert number",
         "eckert",
         "v^2 / (cp dt)",
         1,
         [F ("v", 2, Speed),
          F ("cp", -1, Specific_Heat),
          F ("dt", -1, Temperature)])];
   function Catalog return Catalog_Access
   is (Numbers'Access);
   subtype Entry_Index is Natural range 0 .. 23;
   function Index_First (Symbol : String) return Entry_Index
   is ((if Symbol = "Re" then 1 else 0)
       + (if Symbol = "Ma" then 2 else 0)
       + (if Symbol = "Fr" then 3 else 0)
       + (if Symbol = "Eu" then 4 else 0)
       + (if Symbol = "Sr" then 5 else 0)
       + (if Symbol = "Kn" then 6 else 0)
       + (if Symbol = "We" then 7 else 0)
       + (if Symbol = "Ca" then 8 else 0)
       + (if Symbol = "Bo" then 9 else 0)
       + (if Symbol = "Sc" then 10 else 0)
       + (if Symbol = "Sh" then 11 else 0)
       + (if Symbol = "Le" then 12 else 0));
   function Index_Last (Symbol : String) return Entry_Index
   is ((if Symbol = "Pe_m" then 13 else 0)
       + (if Symbol = "Pr" then 14 else 0)
       + (if Symbol = "Nu" then 15 else 0)
       + (if Symbol = "Bi" then 16 else 0)
       + (if Symbol = "Pe" then 17 else 0)
       + (if Symbol = "St" then 18 else 0)
       + (if Symbol = "Fo" then 19 else 0)
       + (if Symbol = "Gr" then 20 else 0)
       + (if Symbol = "Ra" then 21 else 0)
       + (if Symbol = "Ri" then 22 else 0)
       + (if Symbol = "Ec" then 23 else 0));
   function Index (Symbol : String) return Entry_Index
   is (if Index_First (Symbol) > 0
       then Index_First (Symbol)
       else Index_Last (Symbol));
   function Find (Symbol : String) return Result
   is (if Index (Symbol) = 0
       then (False, Invalid ("symbol", "must be a known catalog symbol"))
       else (True, Numbers (Index (Symbol))'Access));
end Ricemath_Dimensional.Catalog;
