repo <- Sys.getenv("RICEMATH_REPO")

read_rows <- function(...) {
  lines <- readLines(file.path(repo, ...), encoding = "UTF-8")
  lines <- lines[!startsWith(lines, "#")]
  columns <- strsplit(lines[1], "\t")[[1]]
  lapply(strsplit(lines[-1], "\t"), function(f) setNames(as.list(f), columns))
}

split_list <- function(s) strsplit(s, ",", fixed = TRUE)[[1]]
text_of <- function(x) paste(x, collapse = ",")

# The first n * 7 integers after n are the variables; `rest` is what follows.
matrix_args <- function(s) {
  a <- as.numeric(split_list(s))
  n <- a[1]
  list(vars = matrix(a[1 + seq_len(7 * n)], ncol = 7, byrow = TRUE), n = n,
       rest = a[-seq_len(1 + 7 * n)])
}

number_text <- function(x) {
  factors <- vapply(x$factors, function(f) {
    paste(f$name, f$exponent, text_of(f$dimension), sep = ":")
  }, "")
  paste(x$symbol, x$name, x$`function`, x$definition, x$denominator,
        paste(factors, collapse = ";"), sep = "|")
}

exact_call <- function(f, s) {
  if (f == "parse_dimension") return(text_of(parse_dimension(s)))
  if (f == "find") return(find_number(s)$`function`)
  if (f == "catalog") return(number_text(catalog(as.numeric(s) + 1)))
  if (f == "format_dimension") {
    a <- as.numeric(split_list(s))
    return(format_dimension(a[1:7], max_chars = a[8]))
  }
  m <- matrix_args(s)
  r <- m$rest
  last <- r[length(r)]
  counted <- function(k, body) text_of(c(k, body))
  if (f == "rank") return(text_of(matrix_rank(m$vars)))
  if (f == "product_dimension") return(text_of(product_dimension(m$vars, r)))
  if (f == "nullspace_basis") {
    out <- nullspace_basis(m$vars, max_rows = last)
    return(counted(nrow(out), sprintf("%.0f", t(out))))
  }
  if (f == "default_repeating") {
    out <- default_repeating(m$vars, max_rows = last)
    return(counted(length(out), out - 1L))
  }
  if (f == "repeating_by_preference") {
    out <- repeating_by_preference(m$vars, r[-length(r)] + 1, max_rows = last)
    return(counted(length(out), out - 1L))
  }
  if (f == "is_repeating_set") return(as.character(as.integer(is_repeating_set(m$vars, r[-1] + 1))))
  if (f == "pi_groups") {
    out <- pi_groups(m$vars, r[1 + seq_len(r[1])] + 1, max_rows = last)
    return(counted(nrow(out), t(out)))
  }
  stop("unknown function ", f)
}

float_call_row <- function(f, s, single) {
  t <- split_list(s)
  if (f %in% c("pi_value", "prototype_value")) {
    n <- as.integer(t[1])
    group <- sprintf("%s/2", t[1 + seq_len(n)])
    rest <- as.numeric(t[-seq_len(1 + n)])
    if (f == "pi_value") return(pi_value(group, rest, single = single))
    return(prototype_value(group, rest[seq_len(n)], rest[n + seq_len(n)], rest[2 * n + 1] + 1,
                           single = single))
  }
  do.call(f, c(as.list(as.numeric(t)), single = single))
}

# NULL when the row passes, else a line that describes the failure.
check_row <- function(row, single) {
  f <- row$`function`
  exact <- !is.null(row$value)
  got <- tryCatch(if (exact) exact_call(f, row$args) else float_call_row(f, row$args, single),
                  ricemath_error = function(e) e)
  label <- "-"
  if (inherits(got, "ricemath_invalid_input")) label <- paste0("InvalidInput:", got$field)
  if (inherits(got, "ricemath_no_value")) label <- "NoValue"
  ok <- label == row$error
  if (ok && label == "-") {
    if (exact) {
      # repeating.tsv and exact.tsv hold the same text forms.
      ok <- identical(enc2utf8(got), row$value)
    } else {
      o <- as.numeric(row$o)
      unit <- (if (single) 2^-23 else 2^-52) * as.numeric(row$scale) +
        (if (single) 2^-126 else 2^-1022)
      ok <- isTRUE(abs(got - o) <= as.numeric(row$k) * unit)
    }
  }
  if (!ok) paste(f, row$args, "expected", row$error, "got", label, format(got)[1])
}

replay <- function(rows, single = FALSE) {
  expect_gt(length(rows), 0)
  failures <- unlist(lapply(rows, check_row, single = single))
  expect_identical(as.character(head(failures, 10)), character(0))
}

files <- c("fixtures/values.tsv", "fixtures/values_f32.tsv", "fixtures/exact.tsv",
           file.path("data", setdiff(list.files(file.path(repo, "tests", "data"), "\\.tsv$"),
                                     "uncertain_reference.tsv")))

for (name in files) {
  test_that(paste("Given", name, "when replayed from R, then every row agrees"), {
    replay(read_rows("tests", name), single = grepl("_f32", name, fixed = TRUE))
  })
}

test_that("Given the named numbers of the header, when the rows are read, then each has a row", {
  header <- readLines(file.path(repo, "capi/include/ricemath_dimensional.h"))
  pattern <- "^int32_t rm_dimensional_(\\w+)\\(double \\w+, .*"
  declared <- sub(pattern, "\\1", grep(pattern, header, value = TRUE))
  covered <- unlist(lapply(files, function(n) vapply(read_rows("tests", n), `[[`, "", "function")))
  expect_length(declared, 42)
  expect_identical(setdiff(declared, covered), character(0))
})
