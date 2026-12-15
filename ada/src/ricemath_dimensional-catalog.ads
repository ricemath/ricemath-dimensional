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
   is (To_Text (Name), Dim, Power);

   Empty_Factor : constant Factor :=
     (Name => To_Text (""), Dim => Dimensionless, Exponent => 0);
   Numbers      : aliased constant Number_Array :=
     [1  =>
        (To_Text ("Re"),
         To_Text ("Reynolds number"),
         To_Text ("reynolds"),
         To_Text ("rho v l / mu"),
         1,
         4,
         [1      => F ("rho", 1, Density),
          2      => F ("v", 1, Speed),
          3      => F ("l", 1, Length),
          4      => F ("mu", -1, Dynamic_Viscosity),
          others => Empty_Factor]),
      2  =>
        (To_Text ("Ma"),
         To_Text ("Mach number"),
         To_Text ("mach"),
         To_Text ("v / c"),
         1,
         2,
         [1      => F ("v", 1, Speed),
          2      => F ("c", -1, Speed),
          others => Empty_Factor]),
      3  =>
        (To_Text ("Fr"),
         To_Text ("Froude number"),
         To_Text ("froude"),
         To_Text ("v / sqrt(g l)"),
         2,
         3,
         [1      => F ("v", 2, Speed),
          2      => F ("g", -1, Acceleration),
          3      => F ("l", -1, Length),
          others => Empty_Factor]),
      4  =>
        (To_Text ("Eu"),
         To_Text ("Euler number"),
         To_Text ("euler"),
         To_Text ("dp / (rho v^2)"),
         1,
         3,
         [1      => F ("dp", 1, Pressure),
          2      => F ("rho", -1, Density),
          3      => F ("v", -2, Speed),
          others => Empty_Factor]),
      5  =>
        (To_Text ("Sr"),
         To_Text ("Strouhal number"),
         To_Text ("strouhal"),
         To_Text ("f l / v"),
         1,
         3,
         [1      => F ("f", 1, Frequency),
          2      => F ("l", 1, Length),
          3      => F ("v", -1, Speed),
          others => Empty_Factor]),
      6  =>
        (To_Text ("Kn"),
         To_Text ("Knudsen number"),
         To_Text ("knudsen"),
         To_Text ("lambda / l"),
         1,
         2,
         [1      => F ("lambda", 1, Length),
          2      => F ("l", -1, Length),
          others => Empty_Factor]),
      7  =>
        (To_Text ("We"),
         To_Text ("Weber number"),
         To_Text ("weber"),
         To_Text ("rho v^2 l / sigma"),
         1,
         4,
         [1      => F ("rho", 1, Density),
          2      => F ("v", 2, Speed),
          3      => F ("l", 1, Length),
          4      => F ("sigma", -1, Surface_Tension),
          others => Empty_Factor]),
      8  =>
        (To_Text ("Ca"),
         To_Text ("capillary number"),
         To_Text ("capillary"),
         To_Text ("mu v / sigma"),
         1,
         3,
         [1      => F ("mu", 1, Dynamic_Viscosity),
          2      => F ("v", 1, Speed),
          3      => F ("sigma", -1, Surface_Tension),
          others => Empty_Factor]),
      9  =>
        (To_Text ("Bo"),
         To_Text ("Bond number"),
         To_Text ("bond"),
         To_Text ("drho g l^2 / sigma"),
         1,
         4,
         [1      => F ("drho", 1, Density),
          2      => F ("g", 1, Acceleration),
          3      => F ("l", 2, Length),
          4      => F ("sigma", -1, Surface_Tension),
          others => Empty_Factor]),
      10 =>
        (To_Text ("Sc"),
         To_Text ("Schmidt number"),
         To_Text ("schmidt"),
         To_Text ("nu / d"),
         1,
         2,
         [1      => F ("nu", 1, Diffusivity),
          2      => F ("d", -1, Diffusivity),
          others => Empty_Factor]),
      11 =>
        (To_Text ("Sh"),
         To_Text ("Sherwood number"),
         To_Text ("sherwood"),
         To_Text ("hm l / d"),
         1,
         3,
         [1      => F ("hm", 1, Speed),
          2      => F ("l", 1, Length),
          3      => F ("d", -1, Diffusivity),
          others => Empty_Factor]),
      12 =>
        (To_Text ("Le"),
         To_Text ("Lewis number"),
         To_Text ("lewis"),
         To_Text ("alpha / d"),
         1,
         2,
         [1      => F ("alpha", 1, Diffusivity),
          2      => F ("d", -1, Diffusivity),
          others => Empty_Factor]),
      13 =>
        (To_Text ("Pe_m"),
         To_Text ("mass transfer Peclet number"),
         To_Text ("mass_peclet"),
         To_Text ("v l / d"),
         1,
         3,
         [1      => F ("v", 1, Speed),
          2      => F ("l", 1, Length),
          3      => F ("d", -1, Diffusivity),
          others => Empty_Factor]),
      14 =>
        (To_Text ("Pr"),
         To_Text ("Prandtl number"),
         To_Text ("prandtl"),
         To_Text ("cp mu / k"),
         1,
         3,
         [1      => F ("cp", 1, Specific_Heat),
          2      => F ("mu", 1, Dynamic_Viscosity),
          3      => F ("k", -1, Thermal_Conductivity),
          others => Empty_Factor]),
      15 =>
        (To_Text ("Nu"),
         To_Text ("Nusselt number"),
         To_Text ("nusselt"),
         To_Text ("h l / k"),
         1,
         3,
         [1      => F ("h", 1, Heat_Transfer_Coefficient),
          2      => F ("l", 1, Length),
          3      => F ("k", -1, Thermal_Conductivity),
          others => Empty_Factor]),
      16 =>
        (To_Text ("Bi"),
         To_Text ("Biot number"),
         To_Text ("biot"),
         To_Text ("h l / k"),
         1,
         3,
         [1      => F ("h", 1, Heat_Transfer_Coefficient),
          2      => F ("l", 1, Length),
          3      => F ("k", -1, Thermal_Conductivity),
          others => Empty_Factor]),
      17 =>
        (To_Text ("Pe"),
         To_Text ("heat transfer Peclet number"),
         To_Text ("peclet"),
         To_Text ("v l / alpha"),
         1,
         3,
         [1      => F ("v", 1, Speed),
          2      => F ("l", 1, Length),
          3      => F ("alpha", -1, Diffusivity),
          others => Empty_Factor]),
      18 =>
        (To_Text ("St"),
         To_Text ("Stanton number"),
         To_Text ("stanton"),
         To_Text ("h / (rho v cp)"),
         1,
         4,
         [1      => F ("h", 1, Heat_Transfer_Coefficient),
          2      => F ("rho", -1, Density),
          3      => F ("v", -1, Speed),
          4      => F ("cp", -1, Specific_Heat),
          others => Empty_Factor]),
      19 =>
        (To_Text ("Fo"),
         To_Text ("Fourier number"),
         To_Text ("fourier"),
         To_Text ("alpha t / l^2"),
         1,
         3,
         [1      => F ("alpha", 1, Diffusivity),
          2      => F ("t", 1, Time),
          3      => F ("l", -2, Length),
          others => Empty_Factor]),
      20 =>
        (To_Text ("Gr"),
         To_Text ("Grashof number"),
         To_Text ("grashof"),
         To_Text ("g beta dt l^3 / nu^2"),
         1,
         5,
         [1      => F ("g", 1, Acceleration),
          2      => F ("beta", 1, Expansion_Coefficient),
          3      => F ("dt", 1, Temperature),
          4      => F ("l", 3, Length),
          5      => F ("nu", -2, Diffusivity),
          others => Empty_Factor]),
      21 =>
        (To_Text ("Ra"),
         To_Text ("Rayleigh number"),
         To_Text ("rayleigh"),
         To_Text ("g beta dt l^3 / (nu alpha)"),
         1,
         6,
         [1      => F ("g", 1, Acceleration),
          2      => F ("beta", 1, Expansion_Coefficient),
          3      => F ("dt", 1, Temperature),
          4      => F ("l", 3, Length),
          5      => F ("nu", -1, Diffusivity),
          6      => F ("alpha", -1, Diffusivity),
          others => Empty_Factor]),
      22 =>
        (To_Text ("Ri"),
         To_Text ("Richardson number"),
         To_Text ("richardson"),
         To_Text ("g beta dt l / v^2"),
         1,
         5,
         [1      => F ("g", 1, Acceleration),
          2      => F ("beta", 1, Expansion_Coefficient),
          3      => F ("dt", 1, Temperature),
          4      => F ("l", 1, Length),
          5      => F ("v", -2, Speed),
          others => Empty_Factor]),
      23 =>
        (To_Text ("Ec"),
         To_Text ("Eckert number"),
         To_Text ("eckert"),
         To_Text ("v^2 / (cp dt)"),
         1,
         3,
         [1      => F ("v", 2, Speed),
          2      => F ("cp", -1, Specific_Heat),
          3      => F ("dt", -1, Temperature),
          others => Empty_Factor])];

   function Catalog return Catalog_Access
   is (Numbers'Access);

   function Find_Last (Symbol : String) return Result;

   function Find (Symbol : String) return Result
   is (if Symbol = Image (Numbers (1).Symbol)
       then (True, Numbers (1)'Access)
       elsif Symbol = Image (Numbers (2).Symbol)
       then (True, Numbers (2)'Access)
       elsif Symbol = Image (Numbers (3).Symbol)
       then (True, Numbers (3)'Access)
       elsif Symbol = Image (Numbers (4).Symbol)
       then (True, Numbers (4)'Access)
       elsif Symbol = Image (Numbers (5).Symbol)
       then (True, Numbers (5)'Access)
       elsif Symbol = Image (Numbers (6).Symbol)
       then (True, Numbers (6)'Access)
       elsif Symbol = Image (Numbers (7).Symbol)
       then (True, Numbers (7)'Access)
       elsif Symbol = Image (Numbers (8).Symbol)
       then (True, Numbers (8)'Access)
       elsif Symbol = Image (Numbers (9).Symbol)
       then (True, Numbers (9)'Access)
       elsif Symbol = Image (Numbers (10).Symbol)
       then (True, Numbers (10)'Access)
       elsif Symbol = Image (Numbers (11).Symbol)
       then (True, Numbers (11)'Access)
       elsif Symbol = Image (Numbers (12).Symbol)
       then (True, Numbers (12)'Access)
       else Find_Last (Symbol));

   function Find_Last (Symbol : String) return Result
   is (if Symbol = Image (Numbers (13).Symbol)
       then (True, Numbers (13)'Access)
       elsif Symbol = Image (Numbers (14).Symbol)
       then (True, Numbers (14)'Access)
       elsif Symbol = Image (Numbers (15).Symbol)
       then (True, Numbers (15)'Access)
       elsif Symbol = Image (Numbers (16).Symbol)
       then (True, Numbers (16)'Access)
       elsif Symbol = Image (Numbers (17).Symbol)
       then (True, Numbers (17)'Access)
       elsif Symbol = Image (Numbers (18).Symbol)
       then (True, Numbers (18)'Access)
       elsif Symbol = Image (Numbers (19).Symbol)
       then (True, Numbers (19)'Access)
       elsif Symbol = Image (Numbers (20).Symbol)
       then (True, Numbers (20)'Access)
       elsif Symbol = Image (Numbers (21).Symbol)
       then (True, Numbers (21)'Access)
       elsif Symbol = Image (Numbers (22).Symbol)
       then (True, Numbers (22)'Access)
       elsif Symbol = Image (Numbers (23).Symbol)
       then (True, Numbers (23)'Access)
       else (False, Invalid ("symbol", "must be a known catalog symbol")));
end Ricemath_Dimensional.Catalog;
