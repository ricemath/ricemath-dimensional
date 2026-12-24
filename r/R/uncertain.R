# Uncertain inputs. An uncertain input is an S3 object of class "uncertain". It is read only
# through `$nominal`, `$std_dev` and the optional `$covariance` (a function of one other
# uncertain input), and combined with the caller's own `-`, `*` and `+`. No package is imported.

is_uncertain <- function(x) inherits(x, "uncertain")

nominal_of <- function(x) if (is_uncertain(x)) as.double(unclass(x)[["nominal"]]) else as.double(x)
std_dev_of <- function(x) if (is_uncertain(x)) as.double(unclass(x)[["std_dev"]]) else 0

uncertain_condition <- function(kind, message, field, input, code) {
  structure(class = c(paste0("ricemath_", kind), "ricemath_error", "error", "condition"),
            list(message = message, call = NULL, code = code, kind = kind,
                 field = field, input = input, reason = message))
}

# The correlation matrix from the covariances of the inputs; empty when all are independent.
correlations <- function(args) {
  n <- length(args)
  m <- diag(1, n)
  found <- FALSE
  for (i in seq_len(n)) for (j in seq_len(n)) if (i < j) {
    a <- args[[i]]; b <- args[[j]]
    sa <- std_dev_of(a); sb <- std_dev_of(b)
    if (is_uncertain(a) && is_uncertain(b) && sa > 0 && sb > 0) {
      cov_fn <- unclass(a)[["covariance"]]
      cov <- if (identical(a, b)) sa * sa else if (is.function(cov_fn)) as.double(cov_fn(b)) else 0
      if (cov != 0) {
        m[i, j] <- m[j, i] <- cov / (sa * sb)
        found <- TRUE
      }
    }
  }
  if (found) as.double(t(m)) else double(0)
}

# One result from named outputs: a number pair is available, a string is the reason.
construct_result <- function(outputs) {
  reasons <- Filter(is.character, outputs)
  available <- Filter(Negate(is.character), outputs)
  if (length(available) == 0L || (length(outputs) == 1L && length(reasons) == 1L)) {
    name <- if (length(reasons)) names(reasons)[1] else "value"
    why <- if (length(reasons)) reasons[[1]] else "no output remains"
    stop(uncertain_condition("unavailable", paste0("unavailable: ", name, ": ", why),
                             name, name, 8L))
  }
  pair <- available[["value"]]
  structure(list(value = pair[[1]], std_dev = pair[[2]], unavailable = as.list(reasons)),
            class = "ricemath_uncertain_result")
}

print.ricemath_uncertain_result <- function(x, ...) {
  cat("ricemath uncertain result\n")
  cat("value: "); print(x$value)
  cat("std_dev:", if (is.null(x$std_dev)) "NA" else format(x$std_dev), "\n")
  for (name in names(x$unavailable)) cat(name, " unavailable: ", x$unavailable[[name]], "\n", sep = "")
  invisible(x)
}

propagate <- function(entry, propagate_entry, args, single) {
  names_in <- names(args)
  nominal <- vapply(args, nominal_of, 0)
  deviation <- vapply(args, std_dev_of, 0)
  for (i in seq_along(args)) {
    s <- deviation[[i]]
    if (is.na(s) || !is.finite(s) || s < 0) {
      stop(uncertain_condition("bad_std_dev",
        paste0("bad_std_dev: std_dev: std_dev of ", names_in[[i]], " must be finite, not < 0"),
        "std_dev", names_in[[i]], 6L))
    }
  }
  res <- .Call(propagate_entry, nominal, deviation, correlations(args))
  if (res$code != 0L) {
    kind <- res$code %% 256L
    input <- res$code %/% 256L
    label <- if (input >= 1L && input <= length(args)) names_in[[input]] else res$field
    if (kind %in% c(6L, 7L, 8L)) {
      name <- c("bad_std_dev", "bad_correlation", "unavailable")[kind - 5L]
      stop(uncertain_condition(name, paste0(name, ": ", res$field, ": ", res$reason),
                               res$field, label, res$code))
    }
    check(res)
  }
  out <- res$value
  note_kind <- out$note %% 256L
  if (note_kind == 2L) {
    construct_result(list(value = "no linear uncertainty: the slope jumps or is undefined"))
  }
  if (note_kind == 1L) {
    position <- out$note %/% 256L
    label <- if (position >= 1L && position <= length(args)) names_in[[position]] else "input"
    warning(structure(class = c("near_limit", "warning", "condition"),
      list(message = paste0("input ", label, " is near a limit or corner"), call = NULL,
           input = label)))
  }
  center <- if (isTRUE(single)) check(.Call(entry, nominal, TRUE)) else out$value
  total <- center
  for (i in seq_along(args)) {
    if (is_uncertain(args[[i]])) total <- total + out$grad[[i]] * (args[[i]] - nominal[[i]])
  }
  construct_result(list(value = list(total, out$std_dev)))
}
