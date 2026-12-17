\name{ricemathdimensional}
\docType{package}
\alias{ricemathdimensional}
\alias{reynolds}
\alias{reynolds_kinematic}
\alias{mach}
\alias{froude}
\alias{euler}
\alias{strouhal}
\alias{knudsen}
\alias{weber}
\alias{capillary}
\alias{bond}
\alias{prandtl}
\alias{nusselt}
\alias{biot}
\alias{peclet}
\alias{stanton}
\alias{fourier}
\alias{schmidt}
\alias{sherwood}
\alias{lewis}
\alias{mass_peclet}
\alias{grashof}
\alias{rayleigh}
\alias{richardson}
\alias{eckert}
\alias{archimedes}
\alias{galilei}
\alias{morton}
\alias{ohnesorge}
\alias{dean}
\alias{rossby}
\alias{ekman}
\alias{cauchy}
\alias{stokes_number}
\alias{hartmann}
\alias{jakob}
\alias{stefan}
\alias{graetz}
\alias{boiling}
\alias{damkohler}
\alias{thiele_modulus}
\alias{mass_stanton}
\alias{mass_biot}
\alias{dimension_product}
\alias{dimension_quotient}
\alias{dimension_power}
\alias{rational}
\alias{rational_add}
\alias{rational_sub}
\alias{rational_mul}
\alias{rational_div}
\alias{rational_neg}
\alias{echelon_form}
\alias{matrix_rank}
\alias{product_dimension}
\alias{nullspace_basis}
\alias{default_repeating}
\alias{repeating_by_preference}
\alias{is_repeating_set}
\alias{pi_groups}
\alias{pi_value}
\alias{prototype_value}
\alias{format_dimension}
\alias{parse_dimension}
\alias{find_number}
\alias{catalog}
\alias{catalog_len}
\alias{library_version}
\title{Dimensional analysis and named numbers}
\description{
Finds combinations of measurements whose units cancel, and computes named numbers
such as the Reynolds number. The page of R users describes each function with its
inputs, units and result:
\url{https://github.com/ricemath/ricemath-dimensional/tree/main/r}
}
\details{
A call that cannot give an answer raises an error of class \code{ricemath_error}:
\code{ricemath_invalid_input} or \code{ricemath_no_value}. Units are SI coherent
units. Positions count from 1.
}
\examples{
reynolds(998.2, 1.5, 0.05, 0.001002)
}
