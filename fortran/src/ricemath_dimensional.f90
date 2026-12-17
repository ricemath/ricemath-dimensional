! Fortran binding of the dimensional C library (capi/include/ricemath_dimensional.h).
! Every function of the header has an interface with the same arguments. A call returns
! the status code: 0 is success. The result goes to the argument `out`.
! Names drop the prefix rm_dimensional_ of the C library. The 24 named numbers and the
! forces have one generic name for the real(c_double) form and the real(c_float) form.
module ricemath_dimensional
  use, intrinsic :: iso_c_binding
  implicit none

  integer(c_int32_t), parameter, public :: rm_ok = 0
  integer(c_int32_t), parameter, public :: rm_invalid_input = 1
  integer(c_int32_t), parameter, public :: rm_no_value = 2
  integer(c_int32_t), parameter, public :: rm_null_pointer = 3
  integer(c_int32_t), parameter, public :: rm_panic = 4
  integer(c_int32_t), parameter, public :: rm_unknown_error = 5
  integer, parameter, public :: rm_base_count = 7
  integer, parameter, public :: rm_max_variables = 16
  integer, parameter, public :: rm_text_size = 99
  integer, parameter, public :: rm_max_factors = 6

  type, bind(C), public :: rm_error_detail
    integer(c_int32_t) :: code
    integer(c_int32_t) :: set
    integer(c_int64_t) :: expected
    integer(c_int64_t) :: found
    integer(c_int64_t) :: index
    real(c_double) :: expected_value
    real(c_double) :: found_value
    character(kind=c_char) :: field(32)
    character(kind=c_char) :: reason(128)
  end type rm_error_detail

  type, bind(C), public :: rm_dimension
    integer(c_int32_t) :: exponents(7)
  end type rm_dimension

  type, bind(C), public :: rm_rational
    integer(c_int64_t) :: num
    integer(c_int64_t) :: den
  end type rm_rational

  type, bind(C), public :: rm_echelon
    type(rm_rational) :: entries(16, 7)
    integer(c_int32_t) :: pivots(7)
    integer(c_int32_t) :: rank
    integer(c_int32_t) :: variables
  end type rm_echelon

  type, bind(C), public :: rm_factor
    type(rm_dimension) :: dimension
    integer(c_int32_t) :: exponent
    character(kind=c_char) :: name(8)
  end type rm_factor

  type, bind(C), public :: rm_number
    character(kind=c_char) :: symbol(8)
    character(kind=c_char) :: name(32)
    character(kind=c_char) :: function(16)
    character(kind=c_char) :: definition(32)
    integer(c_int32_t) :: denominator
    integer(c_int32_t) :: factor_count
    type(rm_factor) :: factors(6)
  end type rm_number
  interface reynolds
    function reynolds_f64(&
        rho, v, l, mu, &
        out, detail) &
      bind(C, name="rm_dimensional_reynolds")
      import
      real(c_double), value :: rho
      real(c_double), value :: v
      real(c_double), value :: l
      real(c_double), value :: mu
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: reynolds_f64
    end function reynolds_f64
    function reynolds_f32(&
        rho, v, l, mu, &
        out, detail) &
      bind(C, name="rm_dimensional_reynolds_f32")
      import
      real(c_float), value :: rho
      real(c_float), value :: v
      real(c_float), value :: l
      real(c_float), value :: mu
      real(c_float), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: reynolds_f32
    end function reynolds_f32
  end interface reynolds
  interface reynolds_kinematic
    function reynolds_kinematic_f64(&
        v, l, nu, out, &
        detail) &
      bind(C, name="rm_dimensional_reynolds_kinematic")
      import
      real(c_double), value :: v
      real(c_double), value :: l
      real(c_double), value :: nu
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: reynolds_kinematic_f64
    end function reynolds_kinematic_f64
    function reynolds_kinematic_f32(&
        v, l, nu, out, &
        detail) &
      bind(C, name="rm_dimensional_reynolds_kinematic_f32")
      import
      real(c_float), value :: v
      real(c_float), value :: l
      real(c_float), value :: nu
      real(c_float), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: reynolds_kinematic_f32
    end function reynolds_kinematic_f32
  end interface reynolds_kinematic
  interface mach
    function mach_f64(v, c, out, detail) &
      bind(C, name="rm_dimensional_mach")
      import
      real(c_double), value :: v
      real(c_double), value :: c
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: mach_f64
    end function mach_f64
    function mach_f32(v, c, out, detail) &
      bind(C, name="rm_dimensional_mach_f32")
      import
      real(c_float), value :: v
      real(c_float), value :: c
      real(c_float), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: mach_f32
    end function mach_f32
  end interface mach
  interface froude
    function froude_f64(&
        v, g, l, out, &
        detail) &
      bind(C, name="rm_dimensional_froude")
      import
      real(c_double), value :: v
      real(c_double), value :: g
      real(c_double), value :: l
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: froude_f64
    end function froude_f64
    function froude_f32(&
        v, g, l, out, &
        detail) &
      bind(C, name="rm_dimensional_froude_f32")
      import
      real(c_float), value :: v
      real(c_float), value :: g
      real(c_float), value :: l
      real(c_float), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: froude_f32
    end function froude_f32
  end interface froude
  interface euler
    function euler_f64(&
        dp, rho, v, out, &
        detail) &
      bind(C, name="rm_dimensional_euler")
      import
      real(c_double), value :: dp
      real(c_double), value :: rho
      real(c_double), value :: v
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: euler_f64
    end function euler_f64
    function euler_f32(&
        dp, rho, v, out, &
        detail) &
      bind(C, name="rm_dimensional_euler_f32")
      import
      real(c_float), value :: dp
      real(c_float), value :: rho
      real(c_float), value :: v
      real(c_float), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: euler_f32
    end function euler_f32
  end interface euler
  interface strouhal
    function strouhal_f64(&
        f, l, v, out, &
        detail) &
      bind(C, name="rm_dimensional_strouhal")
      import
      real(c_double), value :: f
      real(c_double), value :: l
      real(c_double), value :: v
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: strouhal_f64
    end function strouhal_f64
    function strouhal_f32(&
        f, l, v, out, &
        detail) &
      bind(C, name="rm_dimensional_strouhal_f32")
      import
      real(c_float), value :: f
      real(c_float), value :: l
      real(c_float), value :: v
      real(c_float), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: strouhal_f32
    end function strouhal_f32
  end interface strouhal
  interface knudsen
    function knudsen_f64(lambda, l, out, detail) &
      bind(C, name="rm_dimensional_knudsen")
      import
      real(c_double), value :: lambda
      real(c_double), value :: l
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: knudsen_f64
    end function knudsen_f64
    function knudsen_f32(lambda, l, out, detail) &
      bind(C, name="rm_dimensional_knudsen_f32")
      import
      real(c_float), value :: lambda
      real(c_float), value :: l
      real(c_float), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: knudsen_f32
    end function knudsen_f32
  end interface knudsen
  interface weber
    function weber_f64(&
        rho, v, l, sigma, &
        out, detail) &
      bind(C, name="rm_dimensional_weber")
      import
      real(c_double), value :: rho
      real(c_double), value :: v
      real(c_double), value :: l
      real(c_double), value :: sigma
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: weber_f64
    end function weber_f64
    function weber_f32(&
        rho, v, l, sigma, &
        out, detail) &
      bind(C, name="rm_dimensional_weber_f32")
      import
      real(c_float), value :: rho
      real(c_float), value :: v
      real(c_float), value :: l
      real(c_float), value :: sigma
      real(c_float), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: weber_f32
    end function weber_f32
  end interface weber
  interface capillary
    function capillary_f64(&
        mu, v, sigma, out, &
        detail) &
      bind(C, name="rm_dimensional_capillary")
      import
      real(c_double), value :: mu
      real(c_double), value :: v
      real(c_double), value :: sigma
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: capillary_f64
    end function capillary_f64
    function capillary_f32(&
        mu, v, sigma, out, &
        detail) &
      bind(C, name="rm_dimensional_capillary_f32")
      import
      real(c_float), value :: mu
      real(c_float), value :: v
      real(c_float), value :: sigma
      real(c_float), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: capillary_f32
    end function capillary_f32
  end interface capillary
  interface bond
    function bond_f64(&
        drho, g, l, sigma, &
        out, detail) &
      bind(C, name="rm_dimensional_bond")
      import
      real(c_double), value :: drho
      real(c_double), value :: g
      real(c_double), value :: l
      real(c_double), value :: sigma
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: bond_f64
    end function bond_f64
    function bond_f32(&
        drho, g, l, sigma, &
        out, detail) &
      bind(C, name="rm_dimensional_bond_f32")
      import
      real(c_float), value :: drho
      real(c_float), value :: g
      real(c_float), value :: l
      real(c_float), value :: sigma
      real(c_float), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: bond_f32
    end function bond_f32
  end interface bond
  interface prandtl
    function prandtl_f64(&
        cp, mu, k, out, &
        detail) &
      bind(C, name="rm_dimensional_prandtl")
      import
      real(c_double), value :: cp
      real(c_double), value :: mu
      real(c_double), value :: k
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: prandtl_f64
    end function prandtl_f64
    function prandtl_f32(&
        cp, mu, k, out, &
        detail) &
      bind(C, name="rm_dimensional_prandtl_f32")
      import
      real(c_float), value :: cp
      real(c_float), value :: mu
      real(c_float), value :: k
      real(c_float), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: prandtl_f32
    end function prandtl_f32
  end interface prandtl
  interface nusselt
    function nusselt_f64(&
        h, l, k, out, &
        detail) &
      bind(C, name="rm_dimensional_nusselt")
      import
      real(c_double), value :: h
      real(c_double), value :: l
      real(c_double), value :: k
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: nusselt_f64
    end function nusselt_f64
    function nusselt_f32(&
        h, l, k, out, &
        detail) &
      bind(C, name="rm_dimensional_nusselt_f32")
      import
      real(c_float), value :: h
      real(c_float), value :: l
      real(c_float), value :: k
      real(c_float), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: nusselt_f32
    end function nusselt_f32
  end interface nusselt
  interface biot
    function biot_f64(&
        h, l, k, out, &
        detail) &
      bind(C, name="rm_dimensional_biot")
      import
      real(c_double), value :: h
      real(c_double), value :: l
      real(c_double), value :: k
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: biot_f64
    end function biot_f64
    function biot_f32(&
        h, l, k, out, &
        detail) &
      bind(C, name="rm_dimensional_biot_f32")
      import
      real(c_float), value :: h
      real(c_float), value :: l
      real(c_float), value :: k
      real(c_float), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: biot_f32
    end function biot_f32
  end interface biot
  interface peclet
    function peclet_f64(&
        v, l, alpha, out, &
        detail) &
      bind(C, name="rm_dimensional_peclet")
      import
      real(c_double), value :: v
      real(c_double), value :: l
      real(c_double), value :: alpha
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: peclet_f64
    end function peclet_f64
    function peclet_f32(&
        v, l, alpha, out, &
        detail) &
      bind(C, name="rm_dimensional_peclet_f32")
      import
      real(c_float), value :: v
      real(c_float), value :: l
      real(c_float), value :: alpha
      real(c_float), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: peclet_f32
    end function peclet_f32
  end interface peclet
  interface stanton
    function stanton_f64(&
        h, rho, v, cp, &
        out, detail) &
      bind(C, name="rm_dimensional_stanton")
      import
      real(c_double), value :: h
      real(c_double), value :: rho
      real(c_double), value :: v
      real(c_double), value :: cp
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: stanton_f64
    end function stanton_f64
    function stanton_f32(&
        h, rho, v, cp, &
        out, detail) &
      bind(C, name="rm_dimensional_stanton_f32")
      import
      real(c_float), value :: h
      real(c_float), value :: rho
      real(c_float), value :: v
      real(c_float), value :: cp
      real(c_float), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: stanton_f32
    end function stanton_f32
  end interface stanton
  interface fourier
    function fourier_f64(&
        alpha, t, l, out, &
        detail) &
      bind(C, name="rm_dimensional_fourier")
      import
      real(c_double), value :: alpha
      real(c_double), value :: t
      real(c_double), value :: l
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: fourier_f64
    end function fourier_f64
    function fourier_f32(&
        alpha, t, l, out, &
        detail) &
      bind(C, name="rm_dimensional_fourier_f32")
      import
      real(c_float), value :: alpha
      real(c_float), value :: t
      real(c_float), value :: l
      real(c_float), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: fourier_f32
    end function fourier_f32
  end interface fourier
  interface schmidt
    function schmidt_f64(nu, d, out, detail) &
      bind(C, name="rm_dimensional_schmidt")
      import
      real(c_double), value :: nu
      real(c_double), value :: d
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: schmidt_f64
    end function schmidt_f64
    function schmidt_f32(nu, d, out, detail) &
      bind(C, name="rm_dimensional_schmidt_f32")
      import
      real(c_float), value :: nu
      real(c_float), value :: d
      real(c_float), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: schmidt_f32
    end function schmidt_f32
  end interface schmidt
  interface sherwood
    function sherwood_f64(&
        hm, l, d, out, &
        detail) &
      bind(C, name="rm_dimensional_sherwood")
      import
      real(c_double), value :: hm
      real(c_double), value :: l
      real(c_double), value :: d
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: sherwood_f64
    end function sherwood_f64
    function sherwood_f32(&
        hm, l, d, out, &
        detail) &
      bind(C, name="rm_dimensional_sherwood_f32")
      import
      real(c_float), value :: hm
      real(c_float), value :: l
      real(c_float), value :: d
      real(c_float), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: sherwood_f32
    end function sherwood_f32
  end interface sherwood
  interface lewis
    function lewis_f64(alpha, d, out, detail) &
      bind(C, name="rm_dimensional_lewis")
      import
      real(c_double), value :: alpha
      real(c_double), value :: d
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: lewis_f64
    end function lewis_f64
    function lewis_f32(alpha, d, out, detail) &
      bind(C, name="rm_dimensional_lewis_f32")
      import
      real(c_float), value :: alpha
      real(c_float), value :: d
      real(c_float), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: lewis_f32
    end function lewis_f32
  end interface lewis
  interface mass_peclet
    function mass_peclet_f64(&
        v, l, d, out, &
        detail) &
      bind(C, name="rm_dimensional_mass_peclet")
      import
      real(c_double), value :: v
      real(c_double), value :: l
      real(c_double), value :: d
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: mass_peclet_f64
    end function mass_peclet_f64
    function mass_peclet_f32(&
        v, l, d, out, &
        detail) &
      bind(C, name="rm_dimensional_mass_peclet_f32")
      import
      real(c_float), value :: v
      real(c_float), value :: l
      real(c_float), value :: d
      real(c_float), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: mass_peclet_f32
    end function mass_peclet_f32
  end interface mass_peclet
  interface grashof
    function grashof_f64(&
        g, beta, dt, l, &
        nu, out, detail) &
      bind(C, name="rm_dimensional_grashof")
      import
      real(c_double), value :: g
      real(c_double), value :: beta
      real(c_double), value :: dt
      real(c_double), value :: l
      real(c_double), value :: nu
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: grashof_f64
    end function grashof_f64
    function grashof_f32(&
        g, beta, dt, l, &
        nu, out, detail) &
      bind(C, name="rm_dimensional_grashof_f32")
      import
      real(c_float), value :: g
      real(c_float), value :: beta
      real(c_float), value :: dt
      real(c_float), value :: l
      real(c_float), value :: nu
      real(c_float), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: grashof_f32
    end function grashof_f32
  end interface grashof
  interface rayleigh
    function rayleigh_f64(&
        g, beta, dt, l, &
        nu, alpha, out, detail) &
      bind(C, name="rm_dimensional_rayleigh")
      import
      real(c_double), value :: g
      real(c_double), value :: beta
      real(c_double), value :: dt
      real(c_double), value :: l
      real(c_double), value :: nu
      real(c_double), value :: alpha
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: rayleigh_f64
    end function rayleigh_f64
    function rayleigh_f32(&
        g, beta, dt, l, &
        nu, alpha, out, detail) &
      bind(C, name="rm_dimensional_rayleigh_f32")
      import
      real(c_float), value :: g
      real(c_float), value :: beta
      real(c_float), value :: dt
      real(c_float), value :: l
      real(c_float), value :: nu
      real(c_float), value :: alpha
      real(c_float), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: rayleigh_f32
    end function rayleigh_f32
  end interface rayleigh
  interface richardson
    function richardson_f64(&
        g, beta, dt, l, &
        v, out, detail) &
      bind(C, name="rm_dimensional_richardson")
      import
      real(c_double), value :: g
      real(c_double), value :: beta
      real(c_double), value :: dt
      real(c_double), value :: l
      real(c_double), value :: v
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: richardson_f64
    end function richardson_f64
    function richardson_f32(&
        g, beta, dt, l, &
        v, out, detail) &
      bind(C, name="rm_dimensional_richardson_f32")
      import
      real(c_float), value :: g
      real(c_float), value :: beta
      real(c_float), value :: dt
      real(c_float), value :: l
      real(c_float), value :: v
      real(c_float), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: richardson_f32
    end function richardson_f32
  end interface richardson
  interface eckert
    function eckert_f64(&
        v, cp, dt, out, &
        detail) &
      bind(C, name="rm_dimensional_eckert")
      import
      real(c_double), value :: v
      real(c_double), value :: cp
      real(c_double), value :: dt
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: eckert_f64
    end function eckert_f64
    function eckert_f32(&
        v, cp, dt, out, &
        detail) &
      bind(C, name="rm_dimensional_eckert_f32")
      import
      real(c_float), value :: v
      real(c_float), value :: cp
      real(c_float), value :: dt
      real(c_float), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: eckert_f32
    end function eckert_f32
  end interface eckert
  interface
    function echelon_form(vars, vars_len, out, detail) &
      bind(C, name="rm_dimensional_echelon_form")
      import
      type(rm_dimension), intent(in) :: vars(*)
      integer(c_size_t), value :: vars_len
      type(rm_echelon), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: echelon_form
    end function echelon_form
  end interface
  interface
    function matrix_rank(vars, vars_len, out, detail) &
      bind(C, name="rm_dimensional_rank")
      import
      type(rm_dimension), intent(in) :: vars(*)
      integer(c_size_t), value :: vars_len
      integer(c_size_t), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: matrix_rank
    end function matrix_rank
  end interface
  interface
    function product_dimension(&
        vars, vars_len, exponents, exponents_len, &
        out, detail) &
      bind(C, name="rm_dimensional_product_dimension")
      import
      type(rm_dimension), intent(in) :: vars(*)
      integer(c_size_t), value :: vars_len
      integer(c_int64_t), intent(in) :: exponents(*)
      integer(c_size_t), value :: exponents_len
      type(rm_dimension), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: product_dimension
    end function product_dimension
  end interface
  interface
    function nullspace_basis(&
        vars, vars_len, out, out_len, &
        out_count, detail) &
      bind(C, name="rm_dimensional_nullspace_basis")
      import
      type(rm_dimension), intent(in) :: vars(*)
      integer(c_size_t), value :: vars_len
      integer(c_int64_t), intent(out) :: out(16,*)
      integer(c_size_t), value :: out_len
      integer(c_size_t), intent(out) :: out_count
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: nullspace_basis
    end function nullspace_basis
  end interface
  interface
    function default_repeating(&
        vars, vars_len, out, out_len, &
        out_count, detail) &
      bind(C, name="rm_dimensional_default_repeating")
      import
      type(rm_dimension), intent(in) :: vars(*)
      integer(c_size_t), value :: vars_len
      integer(c_size_t), intent(out) :: out(*)
      integer(c_size_t), value :: out_len
      integer(c_size_t), intent(out) :: out_count
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: default_repeating
    end function default_repeating
  end interface
  interface
    function pi_groups(&
        vars, vars_len, repeating, repeating_len, &
        out, out_len, out_count, detail) &
      bind(C, name="rm_dimensional_pi_groups")
      import
      type(rm_dimension), intent(in) :: vars(*)
      integer(c_size_t), value :: vars_len
      integer(c_size_t), intent(in) :: repeating(*)
      integer(c_size_t), value :: repeating_len
      type(rm_rational), intent(out) :: out(16,*)
      integer(c_size_t), value :: out_len
      integer(c_size_t), intent(out) :: out_count
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: pi_groups
    end function pi_groups
  end interface
  interface
    function dimension_product(a, b, out, detail) &
      bind(C, name="rm_dimensional_dimension_product")
      import
      type(rm_dimension), intent(in) :: a
      type(rm_dimension), intent(in) :: b
      type(rm_dimension), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: dimension_product
    end function dimension_product
  end interface
  interface
    function dimension_quotient(a, b, out, detail) &
      bind(C, name="rm_dimensional_dimension_quotient")
      import
      type(rm_dimension), intent(in) :: a
      type(rm_dimension), intent(in) :: b
      type(rm_dimension), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: dimension_quotient
    end function dimension_quotient
  end interface
  interface
    function dimension_power(a, k, out, detail) &
      bind(C, name="rm_dimensional_dimension_power")
      import
      type(rm_dimension), intent(in) :: a
      integer(c_int32_t), value :: k
      type(rm_dimension), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: dimension_power
    end function dimension_power
  end interface
  interface
    function rational_new(num, den, out, detail) &
      bind(C, name="rm_dimensional_rational_new")
      import
      integer(c_int64_t), value :: num
      integer(c_int64_t), value :: den
      type(rm_rational), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: rational_new
    end function rational_new
  end interface
  interface
    function rational_checked_add(a, b, out, detail) &
      bind(C, name="rm_dimensional_rational_checked_add")
      import
      type(rm_rational), intent(in) :: a
      type(rm_rational), intent(in) :: b
      type(rm_rational), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: rational_checked_add
    end function rational_checked_add
  end interface
  interface
    function rational_checked_sub(a, b, out, detail) &
      bind(C, name="rm_dimensional_rational_checked_sub")
      import
      type(rm_rational), intent(in) :: a
      type(rm_rational), intent(in) :: b
      type(rm_rational), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: rational_checked_sub
    end function rational_checked_sub
  end interface
  interface
    function rational_checked_mul(a, b, out, detail) &
      bind(C, name="rm_dimensional_rational_checked_mul")
      import
      type(rm_rational), intent(in) :: a
      type(rm_rational), intent(in) :: b
      type(rm_rational), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: rational_checked_mul
    end function rational_checked_mul
  end interface
  interface
    function rational_checked_div(a, b, out, detail) &
      bind(C, name="rm_dimensional_rational_checked_div")
      import
      type(rm_rational), intent(in) :: a
      type(rm_rational), intent(in) :: b
      type(rm_rational), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: rational_checked_div
    end function rational_checked_div
  end interface
  interface
    function rational_checked_neg(a, out, detail) &
      bind(C, name="rm_dimensional_rational_checked_neg")
      import
      type(rm_rational), intent(in) :: a
      type(rm_rational), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: rational_checked_neg
    end function rational_checked_neg
  end interface
  interface
    function format_dimension(&
        d, buf, buf_len, text_len, &
        detail) &
      bind(C, name="rm_dimensional_format_dimension")
      import
      type(rm_dimension), intent(in) :: d
      character(kind=c_char), intent(out) :: buf(*)
      integer(c_size_t), value :: buf_len
      integer(c_size_t), intent(out) :: text_len
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: format_dimension
    end function format_dimension
  end interface
  interface
    function parse_dimension(text, text_len, out, detail) &
      bind(C, name="rm_dimensional_parse_dimension")
      import
      character(kind=c_char), intent(in) :: text(*)
      integer(c_size_t), value :: text_len
      type(rm_dimension), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: parse_dimension
    end function parse_dimension
  end interface
  interface
    function find_number(symbol, symbol_len, out, detail) &
      bind(C, name="rm_dimensional_find")
      import
      character(kind=c_char), intent(in) :: symbol(*)
      integer(c_size_t), value :: symbol_len
      type(rm_number), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: find_number
    end function find_number
  end interface
  interface
    function catalog(index, out, detail) &
      bind(C, name="rm_dimensional_catalog")
      import
      integer(c_size_t), value :: index
      type(rm_number), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: catalog
    end function catalog
  end interface
  interface archimedes
    function archimedes_f64(&
        rho, drho, g, l, &
        mu, out, detail) &
      bind(C, name="rm_dimensional_archimedes")
      import
      real(c_double), value :: rho
      real(c_double), value :: drho
      real(c_double), value :: g
      real(c_double), value :: l
      real(c_double), value :: mu
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: archimedes_f64
    end function archimedes_f64
    function archimedes_f32(&
        rho, drho, g, l, &
        mu, out, detail) &
      bind(C, name="rm_dimensional_archimedes_f32")
      import
      real(c_float), value :: rho
      real(c_float), value :: drho
      real(c_float), value :: g
      real(c_float), value :: l
      real(c_float), value :: mu
      real(c_float), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: archimedes_f32
    end function archimedes_f32
  end interface archimedes
  interface galilei
    function galilei_f64(&
        g, l, nu, out, &
        detail) &
      bind(C, name="rm_dimensional_galilei")
      import
      real(c_double), value :: g
      real(c_double), value :: l
      real(c_double), value :: nu
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: galilei_f64
    end function galilei_f64
    function galilei_f32(&
        g, l, nu, out, &
        detail) &
      bind(C, name="rm_dimensional_galilei_f32")
      import
      real(c_float), value :: g
      real(c_float), value :: l
      real(c_float), value :: nu
      real(c_float), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: galilei_f32
    end function galilei_f32
  end interface galilei
  interface morton
    function morton_f64(&
        g, mu, drho, rho, &
        sigma, out, detail) &
      bind(C, name="rm_dimensional_morton")
      import
      real(c_double), value :: g
      real(c_double), value :: mu
      real(c_double), value :: drho
      real(c_double), value :: rho
      real(c_double), value :: sigma
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: morton_f64
    end function morton_f64
    function morton_f32(&
        g, mu, drho, rho, &
        sigma, out, detail) &
      bind(C, name="rm_dimensional_morton_f32")
      import
      real(c_float), value :: g
      real(c_float), value :: mu
      real(c_float), value :: drho
      real(c_float), value :: rho
      real(c_float), value :: sigma
      real(c_float), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: morton_f32
    end function morton_f32
  end interface morton
  interface ohnesorge
    function ohnesorge_f64(&
        mu, rho, sigma, l, &
        out, detail) &
      bind(C, name="rm_dimensional_ohnesorge")
      import
      real(c_double), value :: mu
      real(c_double), value :: rho
      real(c_double), value :: sigma
      real(c_double), value :: l
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: ohnesorge_f64
    end function ohnesorge_f64
    function ohnesorge_f32(&
        mu, rho, sigma, l, &
        out, detail) &
      bind(C, name="rm_dimensional_ohnesorge_f32")
      import
      real(c_float), value :: mu
      real(c_float), value :: rho
      real(c_float), value :: sigma
      real(c_float), value :: l
      real(c_float), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: ohnesorge_f32
    end function ohnesorge_f32
  end interface ohnesorge
  interface dean
    function dean_f64(&
        rho, v, d, mu, &
        dc, out, detail) &
      bind(C, name="rm_dimensional_dean")
      import
      real(c_double), value :: rho
      real(c_double), value :: v
      real(c_double), value :: d
      real(c_double), value :: mu
      real(c_double), value :: dc
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: dean_f64
    end function dean_f64
    function dean_f32(&
        rho, v, d, mu, &
        dc, out, detail) &
      bind(C, name="rm_dimensional_dean_f32")
      import
      real(c_float), value :: rho
      real(c_float), value :: v
      real(c_float), value :: d
      real(c_float), value :: mu
      real(c_float), value :: dc
      real(c_float), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: dean_f32
    end function dean_f32
  end interface dean
  interface rossby
    function rossby_f64(&
        v, f, l, out, &
        detail) &
      bind(C, name="rm_dimensional_rossby")
      import
      real(c_double), value :: v
      real(c_double), value :: f
      real(c_double), value :: l
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: rossby_f64
    end function rossby_f64
    function rossby_f32(&
        v, f, l, out, &
        detail) &
      bind(C, name="rm_dimensional_rossby_f32")
      import
      real(c_float), value :: v
      real(c_float), value :: f
      real(c_float), value :: l
      real(c_float), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: rossby_f32
    end function rossby_f32
  end interface rossby
  interface ekman
    function ekman_f64(&
        nu, f, l, out, &
        detail) &
      bind(C, name="rm_dimensional_ekman")
      import
      real(c_double), value :: nu
      real(c_double), value :: f
      real(c_double), value :: l
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: ekman_f64
    end function ekman_f64
    function ekman_f32(&
        nu, f, l, out, &
        detail) &
      bind(C, name="rm_dimensional_ekman_f32")
      import
      real(c_float), value :: nu
      real(c_float), value :: f
      real(c_float), value :: l
      real(c_float), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: ekman_f32
    end function ekman_f32
  end interface ekman
  interface cauchy
    function cauchy_f64(&
        rho, v, k_bulk, out, &
        detail) &
      bind(C, name="rm_dimensional_cauchy")
      import
      real(c_double), value :: rho
      real(c_double), value :: v
      real(c_double), value :: k_bulk
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: cauchy_f64
    end function cauchy_f64
    function cauchy_f32(&
        rho, v, k_bulk, out, &
        detail) &
      bind(C, name="rm_dimensional_cauchy_f32")
      import
      real(c_float), value :: rho
      real(c_float), value :: v
      real(c_float), value :: k_bulk
      real(c_float), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: cauchy_f32
    end function cauchy_f32
  end interface cauchy
  interface stokes_number
    function stokes_number_f64(&
        tau, v, l, out, &
        detail) &
      bind(C, name="rm_dimensional_stokes_number")
      import
      real(c_double), value :: tau
      real(c_double), value :: v
      real(c_double), value :: l
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: stokes_number_f64
    end function stokes_number_f64
    function stokes_number_f32(&
        tau, v, l, out, &
        detail) &
      bind(C, name="rm_dimensional_stokes_number_f32")
      import
      real(c_float), value :: tau
      real(c_float), value :: v
      real(c_float), value :: l
      real(c_float), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: stokes_number_f32
    end function stokes_number_f32
  end interface stokes_number
  interface hartmann
    function hartmann_f64(&
        b, l, sigma_e, mu, &
        out, detail) &
      bind(C, name="rm_dimensional_hartmann")
      import
      real(c_double), value :: b
      real(c_double), value :: l
      real(c_double), value :: sigma_e
      real(c_double), value :: mu
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: hartmann_f64
    end function hartmann_f64
    function hartmann_f32(&
        b, l, sigma_e, mu, &
        out, detail) &
      bind(C, name="rm_dimensional_hartmann_f32")
      import
      real(c_float), value :: b
      real(c_float), value :: l
      real(c_float), value :: sigma_e
      real(c_float), value :: mu
      real(c_float), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: hartmann_f32
    end function hartmann_f32
  end interface hartmann
  interface jakob
    function jakob_f64(&
        cp, dt, h_fg, out, &
        detail) &
      bind(C, name="rm_dimensional_jakob")
      import
      real(c_double), value :: cp
      real(c_double), value :: dt
      real(c_double), value :: h_fg
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: jakob_f64
    end function jakob_f64
    function jakob_f32(&
        cp, dt, h_fg, out, &
        detail) &
      bind(C, name="rm_dimensional_jakob_f32")
      import
      real(c_float), value :: cp
      real(c_float), value :: dt
      real(c_float), value :: h_fg
      real(c_float), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: jakob_f32
    end function jakob_f32
  end interface jakob
  interface stefan
    function stefan_f64(&
        cp, dt, l_f, out, &
        detail) &
      bind(C, name="rm_dimensional_stefan")
      import
      real(c_double), value :: cp
      real(c_double), value :: dt
      real(c_double), value :: l_f
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: stefan_f64
    end function stefan_f64
    function stefan_f32(&
        cp, dt, l_f, out, &
        detail) &
      bind(C, name="rm_dimensional_stefan_f32")
      import
      real(c_float), value :: cp
      real(c_float), value :: dt
      real(c_float), value :: l_f
      real(c_float), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: stefan_f32
    end function stefan_f32
  end interface stefan
  interface graetz
    function graetz_f64(&
        v, d, x, alpha, &
        out, detail) &
      bind(C, name="rm_dimensional_graetz")
      import
      real(c_double), value :: v
      real(c_double), value :: d
      real(c_double), value :: x
      real(c_double), value :: alpha
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: graetz_f64
    end function graetz_f64
    function graetz_f32(&
        v, d, x, alpha, &
        out, detail) &
      bind(C, name="rm_dimensional_graetz_f32")
      import
      real(c_float), value :: v
      real(c_float), value :: d
      real(c_float), value :: x
      real(c_float), value :: alpha
      real(c_float), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: graetz_f32
    end function graetz_f32
  end interface graetz
  interface boiling
    function boiling_f64(&
        q, mass_flux, h_fg, out, &
        detail) &
      bind(C, name="rm_dimensional_boiling")
      import
      real(c_double), value :: q
      real(c_double), value :: mass_flux
      real(c_double), value :: h_fg
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: boiling_f64
    end function boiling_f64
    function boiling_f32(&
        q, mass_flux, h_fg, out, &
        detail) &
      bind(C, name="rm_dimensional_boiling_f32")
      import
      real(c_float), value :: q
      real(c_float), value :: mass_flux
      real(c_float), value :: h_fg
      real(c_float), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: boiling_f32
    end function boiling_f32
  end interface boiling
  interface damkohler
    function damkohler_f64(&
        k, l, v, out, &
        detail) &
      bind(C, name="rm_dimensional_damkohler")
      import
      real(c_double), value :: k
      real(c_double), value :: l
      real(c_double), value :: v
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: damkohler_f64
    end function damkohler_f64
    function damkohler_f32(&
        k, l, v, out, &
        detail) &
      bind(C, name="rm_dimensional_damkohler_f32")
      import
      real(c_float), value :: k
      real(c_float), value :: l
      real(c_float), value :: v
      real(c_float), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: damkohler_f32
    end function damkohler_f32
  end interface damkohler
  interface thiele_modulus
    function thiele_modulus_f64(&
        l, k, d, out, &
        detail) &
      bind(C, name="rm_dimensional_thiele_modulus")
      import
      real(c_double), value :: l
      real(c_double), value :: k
      real(c_double), value :: d
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: thiele_modulus_f64
    end function thiele_modulus_f64
    function thiele_modulus_f32(&
        l, k, d, out, &
        detail) &
      bind(C, name="rm_dimensional_thiele_modulus_f32")
      import
      real(c_float), value :: l
      real(c_float), value :: k
      real(c_float), value :: d
      real(c_float), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: thiele_modulus_f32
    end function thiele_modulus_f32
  end interface thiele_modulus
  interface mass_stanton
    function mass_stanton_f64(hm, v, out, detail) &
      bind(C, name="rm_dimensional_mass_stanton")
      import
      real(c_double), value :: hm
      real(c_double), value :: v
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: mass_stanton_f64
    end function mass_stanton_f64
    function mass_stanton_f32(hm, v, out, detail) &
      bind(C, name="rm_dimensional_mass_stanton_f32")
      import
      real(c_float), value :: hm
      real(c_float), value :: v
      real(c_float), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: mass_stanton_f32
    end function mass_stanton_f32
  end interface mass_stanton
  interface mass_biot
    function mass_biot_f64(&
        hm, l, d, out, &
        detail) &
      bind(C, name="rm_dimensional_mass_biot")
      import
      real(c_double), value :: hm
      real(c_double), value :: l
      real(c_double), value :: d
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: mass_biot_f64
    end function mass_biot_f64
    function mass_biot_f32(&
        hm, l, d, out, &
        detail) &
      bind(C, name="rm_dimensional_mass_biot_f32")
      import
      real(c_float), value :: hm
      real(c_float), value :: l
      real(c_float), value :: d
      real(c_float), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: mass_biot_f32
    end function mass_biot_f32
  end interface mass_biot
  interface
    function catalog_len() &
      bind(C, name="rm_dimensional_catalog_len")
      import
      integer(c_size_t) :: catalog_len
    end function catalog_len
  end interface
  interface
    function error_kind(code) &
      bind(C, name="rm_dimensional_error_kind")
      import
      integer(c_int32_t), value :: code
      integer(c_int32_t) :: error_kind
    end function error_kind
  end interface
  interface
    function error_kind_name(code) &
      bind(C, name="rm_dimensional_error_kind_name")
      import
      integer(c_int32_t), value :: code
      type(c_ptr) :: error_kind_name
    end function error_kind_name
  end interface
  interface
    function library_version() &
      bind(C, name="rm_dimensional_version")
      import
      type(c_ptr) :: library_version
    end function library_version
  end interface
  interface
    function repeating_by_preference(&
        vars, vars_len, order, order_len, &
        out, out_len, out_count, detail) &
      bind(C, name="rm_dimensional_repeating_by_preference")
      import
      type(rm_dimension), intent(in) :: vars(*)
      integer(c_size_t), value :: vars_len
      integer(c_size_t), intent(in) :: order(*)
      integer(c_size_t), value :: order_len
      integer(c_size_t), intent(out) :: out(*)
      integer(c_size_t), value :: out_len
      integer(c_size_t), intent(out) :: out_count
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: repeating_by_preference
    end function repeating_by_preference
  end interface
  interface
    function is_repeating_set(&
        vars, vars_len, repeating, repeating_len, &
        out, detail) &
      bind(C, name="rm_dimensional_is_repeating_set")
      import
      type(rm_dimension), intent(in) :: vars(*)
      integer(c_size_t), value :: vars_len
      integer(c_size_t), intent(in) :: repeating(*)
      integer(c_size_t), value :: repeating_len
      integer(c_size_t), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: is_repeating_set
    end function is_repeating_set
  end interface
  interface pi_value
    function pi_value_f64(&
        group, group_len, values, values_len, &
        out, detail) &
      bind(C, name="rm_dimensional_pi_value")
      import
      type(rm_rational), intent(in) :: group(*)
      integer(c_size_t), value :: group_len
      real(c_double), intent(in) :: values(*)
      integer(c_size_t), value :: values_len
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: pi_value_f64
    end function pi_value_f64
    function pi_value_f32(&
        group, group_len, values, values_len, &
        out, detail) &
      bind(C, name="rm_dimensional_pi_value_f32")
      import
      type(rm_rational), intent(in) :: group(*)
      integer(c_size_t), value :: group_len
      real(c_float), intent(in) :: values(*)
      integer(c_size_t), value :: values_len
      real(c_float), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: pi_value_f32
    end function pi_value_f32
  end interface pi_value
  interface prototype_value
    function prototype_value_f64(&
        group, group_len, model, model_len, &
        prototype, prototype_len, unknown, out, &
        detail) &
      bind(C, name="rm_dimensional_prototype_value")
      import
      type(rm_rational), intent(in) :: group(*)
      integer(c_size_t), value :: group_len
      real(c_double), intent(in) :: model(*)
      integer(c_size_t), value :: model_len
      real(c_double), intent(in) :: prototype(*)
      integer(c_size_t), value :: prototype_len
      integer(c_size_t), value :: unknown
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: prototype_value_f64
    end function prototype_value_f64
    function prototype_value_f32(&
        group, group_len, model, model_len, &
        prototype, prototype_len, unknown, out, &
        detail) &
      bind(C, name="rm_dimensional_prototype_value_f32")
      import
      type(rm_rational), intent(in) :: group(*)
      integer(c_size_t), value :: group_len
      real(c_float), intent(in) :: model(*)
      integer(c_size_t), value :: model_len
      real(c_float), intent(in) :: prototype(*)
      integer(c_size_t), value :: prototype_len
      integer(c_size_t), value :: unknown
      real(c_float), intent(out) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: prototype_value_f32
    end function prototype_value_f32
  end interface prototype_value

contains

  ! The text of a C character array, up to the first 0 byte.
  function text_of(chars) result(text)
    character(kind=c_char), intent(in) :: chars(:)
    character(len=:), allocatable :: text
    integer :: n
    n = 0
    do while (n < size(chars))
      if (chars(n + 1) == c_null_char) exit
      n = n + 1
    end do
    allocate (character(len=n) :: text)
    text = transfer(chars(1:n), text)
  end function text_of

  ! The static text that a C function returns as a pointer.
  function c_text(pointer) result(text)
    type(c_ptr), intent(in) :: pointer
    character(len=:), allocatable :: text
    character(kind=c_char), pointer :: chars(:)
    integer :: n
    if (.not. c_associated(pointer)) then
      text = ''
      return
    end if
    call c_f_pointer(pointer, chars, [4096])
    n = 0
    do while (n < 4096)
      if (chars(n + 1) == c_null_char) exit
      n = n + 1
    end do
    allocate (character(len=n) :: text)
    text = transfer(chars(1:n), text)
  end function c_text

  ! The name of the error kind of a status code, for example invalid_input.
  function error_kind_name_text(code) result(text)
    integer(c_int32_t), intent(in) :: code
    character(len=:), allocatable :: text
    text = c_text(error_kind_name(code))
  end function error_kind_name_text

  ! The version of the C library.
  function library_version_text() result(text)
    character(len=:), allocatable :: text
    text = c_text(library_version())
  end function library_version_text

end module ricemath_dimensional
