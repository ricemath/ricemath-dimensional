! Checks of the measured Fortran generics. Exits with a nonzero code at the first
! failed check. Numbers here are test numbers; the reference rows are run by
! tests/dimensional_fortran.rs.
program measured_checks
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic
  use ricemath_dimensional_measured
  implicit none
  type(measured_result) :: r, keep
  type(rm_error_detail) :: d
  integer(c_int32_t) :: s
  real(c_double) :: plain, id4(4, 4), tiny_corr(2, 2)
  integer :: i

  call plain_unchanged()
  call exact_and_identity()
  call invalid_inputs()
  call limits()
  call corners()
  call jumps()
  print '(a)', 'measured_checks ok'

contains

  subroutine check(ok, label)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: label
    if (.not. ok) then
      print '(2a)', 'FAILED: ', label
      error stop 1
    end if
  end subroutine check

  ! The plain generic and the measured generic share one name.
  subroutine plain_unchanged()
    s = reynolds(1.25_c_double, 1.625_c_double, 2.0_c_double, 2.375_c_double, plain)
    call check(s == 0, 'plain call')
    s = reynolds(measured(1.25_c_double, 0.01_c_double), measured(1.625_c_double, 0.01_c_double), &
                 measured(2.0_c_double, 0.01_c_double), measured(2.375_c_double, 0.01_c_double), r)
    call check(s == 0, 'measured call')
    call check(transfer(r%value, 1_c_int64_t) == transfer(plain, 1_c_int64_t), 'nominal bits')
    call check(size(r%gradient) == 4, 'gradient size')
    call check(note_text(r%note) == 'none', 'no note')
  end subroutine plain_unchanged

  subroutine exact_and_identity()
    type(measured) :: a, b, c, e
    a = measured(1.25_c_double, 0.0_c_double)
    b = measured(1.625_c_double, 0.0_c_double)
    c = measured(2.0_c_double, 0.0_c_double)
    e = measured(2.375_c_double, 0.0_c_double)
    s = reynolds(a, b, c, e, r)
    call check(s == 0 .and. r%std_dev == 0.0_c_double, 'exact inputs give zero deviation')
    call check(all(r%gradient /= 0.0_c_double), 'gradient of exact inputs')
    a%std_dev = 0.01_c_double
    b%std_dev = 0.02_c_double
    s = reynolds(a, b, c, e, r)
    id4 = 0.0_c_double
    do i = 1, 4
      id4(i, i) = 1.0_c_double
    end do
    s = reynolds(a, b, c, e, keep, id4)
    call check(s == 0 .and. keep%std_dev == r%std_dev, 'omitted correlation is identity')
    id4(1, 2) = 0.5_c_double
    id4(2, 1) = 0.5_c_double
    s = reynolds(a, b, c, e, keep, id4)
    call check(s == 0 .and. keep%std_dev /= r%std_dev, 'correlation changes variance')
    s = reynolds(a, b, c, e, keep, tiny_corr)
    call check(s == rm_bad_correlation, 'wrong matrix shape')
  end subroutine exact_and_identity

  subroutine invalid_inputs()
    type(measured) :: a, b
    real(c_double) :: bad(3)
    bad = [-1.0_c_double, ieee_value(1.0_c_double, ieee_positive_inf), ieee_value(1.0_c_double, ieee_quiet_nan)]
    a = measured(1.0_c_double, 0.1_c_double)
    do i = 1, 3
      b = measured(3.0_c_double, bad(i))
      r%value = 7.0_c_double
      s = schmidt(a, b, r, detail=d)
      call check(modulo(s, 256) == rm_bad_std_dev, 'bad std_dev status')
      call check(text_of(d%field) == 'std_dev', 'bad std_dev field')
      call check(r%value == 7.0_c_double, 'out unchanged on failure')
    end do
    b = measured(-3.0_c_double, 0.1_c_double)
    s = schmidt(a, b, r, detail=d)
    call check(modulo(s, 256) == rm_invalid_input, 'nominal failure keeps plain reason')
  end subroutine invalid_inputs

  subroutine limits()
    s = schmidt(measured(1.0_c_double, 0.6_c_double), measured(3.0_c_double, 0.0_c_double), r)
    call check(s == 0, 'near limit succeeds')
    call check(abs(r%value - 1.0_c_double / 3.0_c_double) < 1.0e-15_c_double, 'full result')
    call check(abs(r%std_dev - 0.2_c_double) < 1.0e-12_c_double, 'full deviation')
    call check(note_text(r%note) == 'near_limit: nu', 'note names input')
    s = schmidt(measured(1.0_c_double, 0.1_c_double), measured(3.0_c_double, 7.0_c_double), r)
    call check(note_text(r%note) == 'near_limit: d', 'second input named')
  end subroutine limits

  subroutine corners()
    type(measured) :: one
    one = measured(1.0_c_double, 0.0_c_double)
    s = reynolds(measured(1.0_c_double, 0.6_c_double), one, measured(1.0_c_double, 0.7_c_double), one, r)
    call check(s == 0, 'corner status')
    call check(note_text(r%note) == 'near_limit: rho', 'first input named')
    call check(r%gradient(1) == 1.0_c_double .and. r%gradient(4) == -1.0_c_double, 'unscaled gradient')
    call check(abs(r%std_dev - sqrt(0.6_c_double**2 + 0.7_c_double**2)) < 1.0e-12_c_double, 'corner deviation')
  end subroutine corners

  subroutine jumps()
    keep%value = 7.0_c_double
    s = eckert(measured(2.0_c_double, 0.0_c_double), measured(4.0_c_double, 0.0_c_double), &
               measured(0.01_c_double, 0.02_c_double), keep)
    call check(modulo(s, 256) == rm_unavailable, 'jump is unavailable')
    call check(keep%value == 7.0_c_double, 'jump writes nothing')
    s = eckert(measured(2.0_c_double, 0.0_c_double), measured(4.0_c_double, 0.0_c_double), &
               measured(0.5_c_double, 0.01_c_double), keep)
    call check(s == 0 .and. abs(keep%gradient(3) + 4.0_c_double / (4.0_c_double * 0.25_c_double)) < 1.0e-9_c_double, 'dt gradient')
  end subroutine jumps

end program measured_checks
