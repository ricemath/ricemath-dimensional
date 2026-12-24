measured_args <- function(fn, values, sds, which = seq_along(values), rho = 0) {
  args <- as.list(values)
  names(args) <- names(formals(fn))[seq_along(values)]
  for (i in which) args[[i]] <- make_uncertain(values[[i]], sds[[i]], id = paste0("b", i), rho = rho)
  args
}

test_that("Given plain calls, when called, then results, signatures and Imports are unchanged", {
  expect_identical(mach(1, 2), 0.5)
  expect_identical(names(formals(reynolds)), c("rho", "v", "l", "mu", "single"))
  expect_false(any(grepl("^Imports", readLines(file.path(Sys.getenv("RICEMATH_REPO"), "r/DESCRIPTION")))))
  expect_error(mach("1", 1), "one number")
})

test_that("Given the reference file, when inputs are measured, then std_dev matches and the nominal bits are plain", {
  rows <- reference_rows()
  expect_gt(length(rows), 100)
  for (row in rows) {
    short <- sub("^.*::", "", row$fn)
    fn <- get(short)
    n <- length(row$values)
    plain <- do.call(fn, as.list(row$values))
    # Every input measured, and then only the last input measured (the others exact).
    for (which in list(seq_len(n), n)) {
      got <- do.call(fn, measured_args(fn, row$values, row$sd, which, row$corr))
      expect_identical(unclass(got$value)$nominal, plain, info = row$fn)
      # The C value and the reference differ only inside the reference tolerance.
      if (length(which) == n) {
        expect_equal(got$std_dev, row$out_sd, tolerance = max(row$rtol, 1e-9, na.rm = TRUE), info = row$fn)
        if (row$corr == 0) {
          expect_equal(unclass(got$value)$std_dev, row$out_sd, tolerance = 1e-6, info = row$fn)
        }
      }
    }
  }
})

test_that("Given one input reused in two calls, when subtracted, then correlations are kept", {
  x <- make_uncertain(3, 0.1, id = "x")
  a <- mach(x, 2)
  b <- mach(x, 4)
  d <- a$value - b$value
  expect_equal(unclass(d)$std_dev, abs(1 / 2 - 1 / 4) * 0.1, tolerance = 1e-12)
  same <- mach(x, 2)$value - mach(x, 2)$value
  expect_equal(unclass(same)$std_dev, 0)
  # Covariance of two different inputs that share a base variable reaches C.
  y <- x * 2
  r <- reynolds(1, x, y, 1)
  # d/dx of x * (2x) at x = 3 is 4x = 12; the correlation is exactly 1.
  expect_equal(r$std_dev, 12 * 0.1, tolerance = 1e-9)
})

test_that("Given invalid measurements, when evaluated, then named errors are raised", {
  for (bad in list(-0.1, Inf, NaN)) {
    raw <- unclass(make_uncertain(1, 0.1, "a"))
    raw$std_dev <- bad
    e <- tryCatch(mach(structure(raw, class = "uncertain"), 2), error = function(e) e)
    expect_s3_class(e, "ricemath_bad_std_dev")
    expect_identical(e$field, "std_dev")
    expect_identical(e$input, "v")
    expect_match(conditionMessage(e), "std_dev")
  }
  expect_error(mach(make_uncertain(1, 0.1), -1), class = "ricemath_error")
  expect_error(mach(make_uncertain(1, 0.1), 0), class = "ricemath_error")
  expect_error(mach(1, make_uncertain(0, 0.1)), class = "ricemath_error")
})

test_that("Given an input near a limit, when run, then a near_limit warning names it", {
  w <- tryCatch(mach(make_uncertain(0.001, 0.01), 2), warning = function(w) w)
  expect_s3_class(w, "near_limit")
  expect_identical(w$input, "v")
  got <- suppressWarnings(mach(make_uncertain(0.001, 0.01), 2))
  expect_s3_class(got, "ricemath_uncertain_result")
})

test_that("Given unavailable outputs, when built and printed, then NA fields show the reason", {
  r <- construct_result(list(value = list(1, 0.5), std_dev = "slope jumps"))
  expect_identical(r$unavailable$std_dev, "slope jumps")
  expect_output(print(r), "std_dev unavailable: slope jumps")
  na <- structure(list(value = 1, std_dev = NA_real_, unavailable = list(std_dev = "jump")),
                  class = "ricemath_uncertain_result")
  expect_output(print(na), "std_dev: NA")
  expect_error(construct_result(list(value = "jump")), class = "ricemath_unavailable")
  expect_error(construct_result(list(a = "x", b = "y")), class = "ricemath_unavailable")
})

test_that("Given an uncertain batch element, when the batch function runs, then a type error is raised", {
  u <- make_uncertain(1, 0.1)
  expect_error(pi_value("0", list(1, u)), class = "ricemath_type_error")
  expect_error(pi_value("0", list(1, u)), "uncertain array elements")
  expect_error(prototype_value("0", list(u), 1, 1), class = "ricemath_type_error")
})
