package body Ricemath_Dimensional.Forces with
    SPARK_Mode => Off  --  float arithmetic
is
   use Arithmetic;
   function "+" (S : String) return Text renames To_Text;
   function Strouhal (F, L, V, Error>
//! Pub Fn Knudsen<T, L, Error>
//! Pub Fn Weber<T, V, L, Sigma, Error>
//! Pub Fn Capillary<T, V, Sigma, Error>
//! Pub Fn Bond<T, G, L, Sigma, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `Spec/Forces.Yaml` | `Strouhal`, `Knudsen`, `Weber`, `Capillary`, `Bond` | `Values.Tsv Strouhal`, ... |
//!
//! Each Function, Its Input Rules (Checked First, In The Order Of The Signature; `P` Finite And
//! Greater Than 0, `N` Finite And Not Negative, `F` Finite, As `Crate, Den)` With The Factors In Exactly This Order
//! (The Tolerances Of The Fixture Rows Were Measured With A Float Mirror Of This Order), L P, V P; Ratio(&[F, L], &[V])
//! Knudsen, L P; Ratio(&[Lambda], &[L])
//! Weber, V N, L P, Sigma P; Ratio(&[Rho, V, V, L], &[Sigma])
//! Capillary, V N, Sigma P; Ratio(&[Mu, V], &[Sigma])
//! Bond, G P, L P, Sigma P; Ratio(&[Drho, G, L, L], &[Sigma])
//! ```
//!
//! - `Strouhal`, Length `L`, Speed `V`.
//! - `Knudsen`, Length `L`.
//! - `Weber`, Speed `V`, Length `L`, //!   Surface Tension `Sigma`.
//! - `Capillary`, Speed `V`, //!   Surface Tension `Sigma`.
//! - `Bond`, //!   Acceleration Of Gravity `G`, Length `L`, Surface Tension `Sigma`.
//!
//! Use `Crate, Value, Rule)` For Each Argument (It Returns The Value).
//! A Rule `F, Not 0` Is `Rule, Rule, Check};
Use Crate, Sqrt_Ratio};

/// The Strouhal Number `Sr = F L / V`.
///
/// # Usage
///
/// Compare An Oscillation Frequency With The Flow Transit Rate; Use [`Crate, `F` Is In Hz, `L` In M, `V` In M/S.
/// All Inputs Must Be Finite, `L > 0`, `V > 0`.
/// Use Frequency In Cycles Per Second, Not Angular Frequency; Zero Speed Is Invalid.
/// Use One Coherent Unit System; Choose `F64` If Inputs Or Results Exceed Finite `F32` Range.
///
/// # Errors
///
/// [`Error, `L <= 0`, Or `V <= 0`.
/// [`Error, Not Material Property Data.
/// Let Value = Strouhal(3.0_F64, 2.0, 4.0).Unwrap();
/// Assert_Eq!(Value.To_Bits(), 1.5_F64.To_Bits());
/// ```
///
/// # See Also
///
/// [`Crate, L, V : Real) return Result
   is (Compute
         (Values'([F, L, V, Error>
//! Pub Fn Knudsen<T, L, Error>
//! Pub Fn Weber<T, V, L, Sigma, Error>
//! Pub Fn Capillary<T, V, Sigma, Error>
//! Pub Fn Bond<T, G, L, Sigma, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `Spec/Forces.Yaml` | `Strouhal`, `Knudsen`, `Weber`, `Capillary`, `Bond` | `Values.Tsv Strouhal`, ... |
//!
//! Each Function, Its Input Rules (Checked First, In The Order Of The Signature; `P` Finite And
//! Greater Than 0, `N` Finite And Not Negative, `F` Finite, As `Crate, Den)` With The Factors In Exactly This Order
//! (The Tolerances Of The Fixture Rows Were Measured With A Float Mirror Of This Order), L P, V P; Ratio(&[F, L], &[V])
//! Knudsen, L P; Ratio(&[Lambda], &[L])
//! Weber, V N, L P, Sigma P; Ratio(&[Rho, V, V, L], &[Sigma])
//! Capillary, V N, Sigma P; Ratio(&[Mu, V], &[Sigma])
//! Bond, G P, L P, Sigma P; Ratio(&[Drho, G, L, L], &[Sigma])
//! ```
//!
//! - `Strouhal`, Length `L`, Speed `V`.
//! - `Knudsen`, Length `L`.
//! - `Weber`, Speed `V`, Length `L`, //!   Surface Tension `Sigma`.
//! - `Capillary`, Speed `V`, //!   Surface Tension `Sigma`.
//! - `Bond`, //!   Acceleration Of Gravity `G`, Length `L`, Surface Tension `Sigma`.
//!
//! Use `Crate, Value, Rule)` For Each Argument (It Returns The Value).
//! A Rule `F, Not 0` Is `Rule, Rule, Check};
Use Crate, Sqrt_Ratio};

/// The Strouhal Number `Sr = F L / V`.
///
/// # Usage
///
/// Compare An Oscillation Frequency With The Flow Transit Rate; Use [`Crate, `F` Is In Hz, `L` In M, `V` In M/S.
/// All Inputs Must Be Finite, `L > 0`, `V > 0`.
/// Use Frequency In Cycles Per Second, Not Angular Frequency; Zero Speed Is Invalid.
/// Use One Coherent Unit System; Choose `F64` If Inputs Or Results Exceed Finite `F32` Range.
///
/// # Errors
///
/// [`Error, `L <= 0`, Or `V <= 0`.
/// [`Error, Not Material Property Data.
/// Let Value = Strouhal(3.0_F64, 2.0, 4.0).Unwrap();
/// Assert_Eq!(Value.To_Bits(), 1.5_F64.To_Bits());
/// ```
///
/// # See Also
///
/// [`Crate, L, V]),
          Values'([F, L]), Values'([V]),
          [+"f", +"l", +"v", +"Error>
//! pub fn knudsen<T", +"l", +"Error>
//! pub fn weber<T", +"v", +"l", +"sigma", +"Error>
//! pub fn capillary<T", +"v", +"sigma", +"Error>
//! pub fn bond<T", +"g", +"l", +"sigma", +"Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/forces.yaml` | `strouhal`", +"`knudsen`", +"`weber`", +"`capillary`", +"`bond` | `values.tsv strouhal`", +"... |
//!
//! Each function", +"its input rules (checked first", +"in the order of the signature; `P` finite and
//! greater than 0", +"`N` finite and not negative", +"`F` finite", +"as `crate", +"den)` with the factors in exactly this order
//! (the tolerances of the fixture rows were measured with a float mirror of this order)", +"l P", +"v P; ratio(&[f", +"l]", +"&[v])
//! knudsen", +"l P; ratio(&[lambda]", +"&[l])
//! weber", +"v N", +"l P", +"sigma P; ratio(&[rho", +"v", +"v", +"l]", +"&[sigma])
//! capillary", +"v N", +"sigma P; ratio(&[mu", +"v]", +"&[sigma])
//! bond", +"g P", +"l P", +"sigma P; ratio(&[drho", +"g", +"l", +"l]", +"&[sigma])
//! ```
//!
//! - `strouhal`", +"length `l`", +"speed `v`.
//! - `knudsen`", +"length `l`.
//! - `weber`", +"speed `v`", +"length `l`", +"//!   surface tension `sigma`.
//! - `capillary`", +"speed `v`", +"//!   surface tension `sigma`.
//! - `bond`", +"//!   acceleration of gravity `g`", +"length `l`", +"surface tension `sigma`.
//!
//! Use `crate", +"value", +"rule)` for each argument (it returns the value).
//! A rule `F", +"not 0` is `Rule", +"Rule", +"check};
use crate", +"sqrt_ratio};

/// The Strouhal number `Sr = f l / v`.
///
/// # Usage
///
/// Compare an oscillation frequency with the flow transit rate; use [`crate", +"`f` is in Hz", +"`l` in m", +"`v` in m/s.
/// All inputs must be finite", +"`l > 0`", +"`v > 0`.
/// Use frequency in cycles per second", +"not angular frequency; zero speed is invalid.
/// Use one coherent unit system; choose `f64` if inputs or results exceed finite `f32` range.
///
/// # Errors
///
/// [`Error", +"`l <= 0`", +"or `v <= 0`.
/// [`Error", +"not material property data.
/// let value = strouhal(3.0_f64", +"2.0", +"4.0).unwrap();
/// assert_eq!(value.to_bits()", +"1.5_f64.to_bits());
/// ```
///
/// # See also
///
/// [`crate", +"l", +"v"],
          [N, P, P]));
   function Knudsen (Lambda, L : Real) return Result
   is (Compute
         (Values'([Lambda, L]),
          Values'([Lambda]), Values'([L]),
          [+"lambda", +"l"],
          [P, P]));
   function Weber (Rho, V, L, Sigma : Real) return Result
   is (Compute
         (Values'([Rho, V, L, Sigma]),
          Values'([Rho, V, V, L]), Values'([Sigma]),
          [+"rho", +"v", +"l", +"sigma"],
          [P, N, P, P]));
   function Capillary (Mu, V, Sigma : Real) return Result
   is (Compute
         (Values'([Mu, V, Sigma]),
          Values'([Mu, V]), Values'([Sigma]),
          [+"mu", +"v", +"sigma"],
          [P, N, P]));
   function Bond (Drho, G, L, Sigma : Real) return Result
   is (Compute
         (Values'([Drho, G, L, Sigma]),
          Values'([Drho, G, L, L]), Values'([Sigma]),
          [+"drho", +"g", +"l", +"sigma"],
          [F, P, P, P]));
   function Archimedes (Rho, Drho, G, L, Mu : Real) return Result
   is (Compute
         (Values'([Rho, Drho, G, L, Mu]),
          Values'([Rho, Drho, G, L, L, L]), Values'([Mu, Mu]),
          [+"rho", +"drho", +"g", +"l", +"mu"],
          [P, F, P, P, P]));
   function Galilei (G, L, Nu : Real) return Result
   is (Compute
         (Values'([G, L, Nu]),
          Values'([G, L, L, L]), Values'([Nu, Nu]),
          [+"g", +"l", +"nu"],
          [P, P, P]));
   function Morton (G, Mu, Drho, Rho, Sigma : Real) return Result
   is (Compute
         (Values'([G, Mu, Drho, Rho, Sigma]),
          Values'([G, Mu, Mu, Mu, Mu, Drho]), Values'([Rho, Rho, Sigma, Sigma, Sigma]),
          [+"g", +"mu", +"drho", +"rho", +"sigma"],
          [P, N, F, P, P]));
   function Ohnesorge (Mu, Rho, Sigma, L : Real) return Result
   is (Compute
         (Values'([Mu, Rho, Sigma, L]),
          Values'([Mu, Mu]), Values'([Rho, Sigma, L]),
          [+"mu", +"rho", +"sigma", +"l"],
          [N, P, P, P], True));
   function Dean (Rho, V, D, Mu, Dc : Real) return Result
   is (Compute
         (Values'([Rho, V, D, Mu, Dc]),
          Values'([Rho, Rho, V, V, D, D, D]), Values'([Mu, Mu, Dc]),
          [+"rho", +"v", +"d", +"mu", +"dc"],
          [P, N, P, P, P], True));
   function Rossby (V, F, L : Real) return Result
   is (Compute
         (Values'([V, F, L]),
          Values'([V]), Values'([F, L]),
          [+"v", +"f", +"l"],
          [N, P, P]));
   function Ekman (Nu, F, L : Real) return Result
   is (Compute
         (Values'([Nu, F, L]),
          Values'([Nu]), Values'([F, L, L]),
          [+"nu", +"f", +"l"],
          [N, P, P]));
   function Cauchy (Rho, V, K_Bulk : Real) return Result
   is (Compute
         (Values'([Rho, V, K_Bulk]),
          Values'([Rho, V, V]), Values'([K_Bulk]),
          [+"rho", +"v", +"k_bulk"],
          [P, N, P]));
   function Stokes_Number (Tau, V, L : Real) return Result
   is (Compute
         (Values'([Tau, V, L]),
          Values'([Tau, V]), Values'([L]),
          [+"tau", +"v", +"l"],
          [N, N, P]));
   function Hartmann (B, L, Sigma_E, Mu : Real) return Result
   is (Compute
         (Values'([B, L, Sigma_E, Mu]),
          Values'([B, B, L, L, Sigma_E]), Values'([Mu]),
          [+"b", +"l", +"sigma_e", +"mu"],
          [N, P, N, P], True));
end Ricemath_Dimensional.Forces;
