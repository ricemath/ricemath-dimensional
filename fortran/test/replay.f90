! Replay of tests/fixtures/values.tsv for reynolds, reynolds_kinematic and mach through the
! Fortran module and the C library. RICEMATH_FIXTURES names the fixture folder. Each row of
! a value must agree within k * (eps * scale + tiny); each error row must give its kind.
program replay
  use, intrinsic :: iso_c_binding
  use ricemath_dimensional
  implicit none
  character(len=*), parameter :: tab = achar(9)
  character(len=2048) :: folder, line
  character(len=256) :: fields(6)
  integer :: unit, ios, n_values, n_errors, n_fail, field_count
  real(c_double) :: a(4), out, want, scale, k, bound
  integer(c_int32_t) :: status
  integer :: argc

  call get_environment_variable('RICEMATH_FIXTURES', folder)
  if (len_trim(folder) == 0) then
    print *, 'RICEMATH_FIXTURES is not set'
    error stop 2
  end if
  open (newunit=unit, file=trim(folder)//'/values.tsv', status='old', action='read', iostat=ios)
  if (ios /= 0) then
    print *, 'cannot open values.tsv'
    error stop 2
  end if
  n_values = 0
  n_errors = 0
  n_fail = 0
  do
    read (unit, '(A)', iostat=ios) line
    if (ios /= 0) exit
    if (line(1:1) == '#') cycle
    call split(line, fields, field_count)
    select case (trim(fields(1)))
    case ('reynolds')
      argc = 4
    case ('reynolds_kinematic')
      argc = 3
    case ('mach')
      argc = 2
    case default
      cycle
    end select
    a = 0.0_c_double
    call numbers(fields(2), a, argc)
    select case (trim(fields(1)))
    case ('reynolds')
      status = reynolds(a(1), a(2), a(3), a(4), out)
    case ('reynolds_kinematic')
      status = reynolds_kinematic(a(1), a(2), a(3), out)
    case ('mach')
      status = mach(a(1), a(2), out)
    end select
    if (trim(fields(3)) == '-') then
      n_values = n_values + 1
      call numbers(fields(4), a, 1)
      want = a(1)
      call numbers(fields(5), a, 1)
      scale = abs(a(1))
      call numbers(fields(6), a, 1)
      k = a(1)
      bound = k * (epsilon(1.0_c_double) * scale + tiny(1.0_c_double))
      if (status /= rm_ok .or. abs(out - want) > bound) then
        n_fail = n_fail + 1
        print *, 'FAIL ', trim(fields(1)), ' ', trim(fields(2))
      end if
    else
      n_errors = n_errors + 1
      if (iand(status, 255_c_int32_t) == rm_ok) then
        n_fail = n_fail + 1
        print *, 'FAIL no error for ', trim(fields(1)), ' ', trim(fields(2))
      end if
    end if
  end do
  close (unit)
  ! A bad input must give a status and no stop.
  status = reynolds(-1.0_c_double, 1.0_c_double, 1.0_c_double, 1.0_c_double, out)
  if (iand(status, 255_c_int32_t) /= rm_invalid_input) then
    n_fail = n_fail + 1
    print *, 'FAIL negative density is not invalid input'
  end if
  print '(A,I0,A,I0,A,I0,A)', 'fortran replay: ', n_values, ' values, ', n_errors, &
    ' rejections, ', n_fail, ' failures'
  if (n_fail > 0 .or. n_values == 0 .or. n_errors == 0) error stop 1

contains

  subroutine split(text, parts, count)
    character(len=*), intent(in) :: text
    character(len=256), intent(out) :: parts(6)
    integer, intent(out) :: count
    integer :: start, stop_at, position
    parts = ''
    count = 0
    start = 1
    do while (count < 6)
      position = index(text(start:), tab)
      count = count + 1
      if (position == 0) then
        parts(count) = text(start:)
        exit
      end if
      stop_at = start + position - 2
      parts(count) = text(start:stop_at)
      start = stop_at + 2
    end do
  end subroutine split

  subroutine numbers(text, values, count)
    character(len=*), intent(in) :: text
    real(c_double), intent(inout) :: values(4)
    integer, intent(in) :: count
    character(len=256) :: copy
    integer :: i
    copy = text
    do i = 1, len(copy)
      if (copy(i:i) == ',') copy(i:i) = ' '
    end do
    read (copy, *) values(1:count)
  end subroutine numbers

end program replay
