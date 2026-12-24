# Errors, input checks and the exact functions.

check <- function(res) {
  if (res$code == 0L) return(res$value)
  kind <- .Call(C_r_error_kind_name, res$code)
  text <- paste(c(kind, res$field, res$reason)[nzchar(c(kind, res$field, res$reason))], collapse = ": ")
  stop(structure(
    class = c(paste0("ricemath_", kind), "ricemath_error", "error", "condition"),
    list(message = text, call = NULL, code = res$code, kind = kind,
         field = res$field, reason = res$reason)
  ))
}

one_number <- function(x, name) {
  if (!(is.numeric(x) || identical(x, NA)) || length(x) != 1L) {
    stop(name, " must be one number", call. = FALSE)
  }
  as.double(x)
}

numbers_of <- function(x, name) {
  if (is.list(x) && any(vapply(x, is_uncertain, NA)) || is_uncertain(x)) {
    stop(structure(class = c("ricemath_type_error", "error", "condition"),
      list(message = paste0(name, ": uncertain array elements are not supported; pass plain numbers"),
           call = NULL)))
  }
  if (!is.numeric(x) && length(x) > 0L) stop(name, " must be numbers", call. = FALSE)
  as.double(x)
}

float_call <- function(entry, propagate_entry, args, single) {
  # An object carries a class attribute; a plain number never does.
  if (any(vapply(args, is.object, NA)) && any(vapply(args, is_uncertain, NA))) {
    return(propagate(entry, propagate_entry, args, single))
  }
  values <- unlist(Map(one_number, args, names(args)), use.names = FALSE)
  check(.Call(entry, values, isTRUE(single)))
}

whole <- function(x, name, low = -2147483647, high = 2147483647) {
  if (!is.numeric(x) || anyNA(x) || any(x != trunc(x)) || any(x < low) || any(x > high)) {
    stop(name, " must be whole numbers from ", low, " to ", high, call. = FALSE)
  }
  suppressWarnings(as.integer(x))
}

# 64-bit whole numbers go to C as text; give a large one as a character string.
int_text <- function(x, name) {
  if (is.character(x)) return(x)
  if (length(x) == 0L) return(character(0))
  if (!is.numeric(x) || anyNA(x) || any(x != trunc(x))) {
    stop(name, " must be whole numbers", call. = FALSE)
  }
  sprintf("%.0f", x)
}

# Positions count from 1 in R and from 0 in C.
position <- function(x, name) {
  if (length(x) == 0L) return(double(0))
  whole(x, name, low = 1) - 1
}

# The lowest 32-bit integer is NA in R, which C reads as that integer.
dimension <- function(x, name = "dimension") {
  if (length(x) != 7L) stop(name, " must hold 7 exponents (M L T I Theta N J)", call. = FALSE)
  whole(x, name, low = -2147483648)
}

# A matrix with one row for each variable, or a list of dimensions.
variables <- function(vars) {
  if (is.list(vars)) {
    return(as.integer(unlist(lapply(vars, dimension, name = "vars"))))
  }
  if (!is.matrix(vars) || ncol(vars) != 7L) {
    stop("vars must be a matrix with 7 columns or a list of dimensions", call. = FALSE)
  }
  whole(c(t(vars)), "vars", low = -2147483648)
}

one_string <- function(x, name) {
  if (!is.character(x) || length(x) != 1L || is.na(x)) {
    stop(name, " must be one string", call. = FALSE)
  }
  x
}

room <- function(x) whole(x, "max_rows", low = 0, high = 65536)

dimension_product <- function(a, b) {
  check(.Call(C_r_dimension_product, dimension(a), dimension(b)))
}
dimension_quotient <- function(a, b) {
  check(.Call(C_r_dimension_quotient, dimension(a), dimension(b)))
}
dimension_power <- function(a, k) check(.Call(C_r_dimension_power, dimension(a), whole(k, "k")))

rational <- function(num, den = 1) {
  check(.Call(C_r_rational_new, int_text(num, "num"), int_text(den, "den")))
}
rational_op <- function(op, a, b) {
  check(.Call(C_r_rational_op, op, int_text(a, "a"), int_text(b, "b")))
}
rational_add <- function(a, b) rational_op(0L, a, b)
rational_sub <- function(a, b) rational_op(1L, a, b)
rational_mul <- function(a, b) rational_op(2L, a, b)
rational_div <- function(a, b) rational_op(3L, a, b)
rational_neg <- function(a) rational_op(4L, a, "0")

echelon_form <- function(vars) check(.Call(C_r_echelon_form, variables(vars)))
matrix_rank <- function(vars) check(.Call(C_r_rank, variables(vars)))
product_dimension <- function(vars, exponents) {
  check(.Call(C_r_product_dimension, variables(vars), int_text(exponents, "exponents")))
}
nullspace_basis <- function(vars, max_rows = 16) {
  check(.Call(C_r_nullspace_basis, variables(vars), room(max_rows)))
}
default_repeating <- function(vars, max_rows = 16) {
  check(.Call(C_r_default_repeating, variables(vars), room(max_rows)))
}
repeating_by_preference <- function(vars, order, max_rows = 16) {
  check(.Call(C_r_repeating_by_preference, variables(vars), position(order, "order"),
              room(max_rows)))
}
is_repeating_set <- function(vars, repeating) {
  check(.Call(C_r_is_repeating_set, variables(vars), position(repeating, "repeating")))
}
pi_groups <- function(vars, repeating, max_rows = 16) {
  check(.Call(C_r_pi_groups, variables(vars), position(repeating, "repeating"), room(max_rows)))
}
pi_value <- function(group, values, single = FALSE) {
  check(.Call(C_r_pi_value, int_text(group, "group"), numbers_of(values, "values"),
              isTRUE(single)))
}
prototype_value <- function(group, model, prototype, unknown, single = FALSE) {
  if (length(unknown) != 1L) stop("unknown must be one position", call. = FALSE)
  check(.Call(C_r_prototype_value, int_text(group, "group"), numbers_of(model, "model"),
              numbers_of(prototype, "prototype"), position(unknown, "unknown"), isTRUE(single)))
}

format_dimension <- function(d, max_chars = 98) {
  check(.Call(C_r_format_dimension, dimension(d),
              whole(max_chars, "max_chars", low = 0, high = 65536)))
}
parse_dimension <- function(text) check(.Call(C_r_parse_dimension, one_string(text, "text")))
find_number <- function(symbol) check(.Call(C_r_find, one_string(symbol, "symbol")))
catalog <- function(index) {
  if (length(index) != 1L) stop("index must be one position", call. = FALSE)
  check(.Call(C_r_catalog, position(index, "index")))
}
catalog_len <- function() .Call(C_r_catalog_len)
library_version <- function() .Call(C_r_version)
