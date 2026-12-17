c_results <- function() {
  path <- file.path(Sys.getenv("RICEMATH_REPO"), "target/r/c_results.tsv")
  fields <- strsplit(readLines(path), "\t")
  setNames(vapply(fields, `[`, "", 2), vapply(fields, `[`, "", 1))
}

test_that("Given the functions without fixtures, when called, then they agree with C", {
  a <- c(1, -1, -2, 0, 0, 0, 0)
  b <- c(0, 1, -1, 0, 0, 0, 0)
  vars <- list(c(1, -3, 0, 0, 0, 0, 0), b, a)
  e <- echelon_form(vars)
  got <- list(
    dimension_product = dimension_product(a, b),
    dimension_quotient = dimension_quotient(a, b),
    dimension_power = dimension_power(a, -3),
    rational = rational(10, -4),
    rational_add = rational_add("3/4", "-5/6"),
    rational_sub = rational_sub("3/4", "-5/6"),
    rational_mul = rational_mul("3/4", "-5/6"),
    rational_div = rational_div("3/4", "-5/6"),
    rational_neg = rational_neg("3/4"),
    echelon_entries = c(e$entries),
    echelon_pivots = e$pivots,
    echelon_rank = e$rank,
    catalog_len = catalog_len(),
    library_version = library_version()
  )
  got <- vapply(got, paste, "", collapse = ",")
  expect_identical(got, c_results()[names(got)])
})

test_that("Given rejected input, when called, then an R error is raised and R continues", {
  err <- tryCatch(reynolds(-1, 1, 1, 1), ricemath_error = function(e) e)
  expect_s3_class(err, "ricemath_invalid_input")
  expect_identical(err$field, "rho")
  expect_error(mach(NA, 1), class = "ricemath_invalid_input")
  expect_error(mach(1, 0), class = "ricemath_error")
  expect_error(rational(1, 0), class = "ricemath_invalid_input")
  expect_error(rational_div("1", "0"), class = "ricemath_error")
  expect_error(rational_add("9223372036854775807", "1"), class = "ricemath_no_value")
  expect_error(dimension_power(c(2, 0, 0, 0, 0, 0, 0), 2147483647), class = "ricemath_no_value")
  expect_error(dimension_product(1:3, 1:3), "7 exponents")
  expect_error(echelon_form(list()), class = "ricemath_invalid_input")
  expect_error(catalog(catalog_len() + 1), class = "ricemath_invalid_input")
  expect_error(find_number("nothing"), class = "ricemath_error")
  expect_error(parse_dimension("??"), class = "ricemath_invalid_input")
  expect_error(catalog(0), "whole numbers")
  expect_error(rational("x"), "whole number")
  expect_error(mach("1", 1), "one number")
  expect_identical(mach(1, 2), 0.5)
})
