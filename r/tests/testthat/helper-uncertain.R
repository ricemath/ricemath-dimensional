# A small offline S3 uncertain class: a linear combination of independent base variables.
# Fields: nominal, std_dev, terms (named coefficients of the base variables), sds (their std_devs).
make_uncertain <- function(nominal, std_dev, id = paste0("v", sample.int(1e9, 1)), rho = 0) {
  x <- build_uncertain(nominal, setNames(1, id), setNames(std_dev, id))
  if (rho == 0) return(x)
  # Distinct inputs share the correlation rho; the same object has its own variance.
  self <- unclass(x)
  self$covariance <- function(other) rho * std_dev * unclass(other)$std_dev
  structure(self, class = "uncertain")
}

build_uncertain <- function(nominal, terms, sds) {
  ids <- names(terms)
  self <- list(nominal = nominal, terms = terms, sds = sds,
               std_dev = sqrt(sum((terms * sds[ids])^2)))
  self$covariance <- function(other) {
    o <- unclass(other)
    shared <- intersect(ids, names(o$terms))
    sum(terms[shared] * o$terms[shared] * sds[shared]^2)
  }
  structure(self, class = "uncertain")
}

Ops.uncertain <- function(e1, e2) {
  lin <- function(x) if (inherits(x, "uncertain")) unclass(x) else list(nominal = x, terms = numeric(0), sds = numeric(0))
  a <- lin(e1); b <- lin(e2)
  ids <- union(names(a$terms), names(b$terms))
  pick <- function(o, id) if (id %in% names(o$terms)) o$terms[[id]] else 0
  sds <- c(a$sds, b$sds)[ids]
  if (.Generic == "+") {
    v <- a$nominal + b$nominal
    t <- vapply(ids, function(i) pick(a, i) + pick(b, i), 0)
  } else if (.Generic == "-") {
    v <- a$nominal - b$nominal
    t <- vapply(ids, function(i) pick(a, i) - pick(b, i), 0)
  } else if (.Generic == "*") {
    v <- a$nominal * b$nominal
    t <- vapply(ids, function(i) pick(a, i) * b$nominal + pick(b, i) * a$nominal, 0)
  } else stop("unsupported operator")
  if (!length(ids)) return(v)
  build_uncertain(v, setNames(t, ids), sds)
}

reference_rows <- function() {
  path <- file.path(Sys.getenv("RICEMATH_REPO"), "tests/data/uncertain_reference.tsv")
  lines <- readLines(path)
  lines <- lines[!startsWith(lines, "#")]
  lapply(strsplit(lines, "\t"), function(f) list(
    fn = f[1], values = as.numeric(strsplit(f[2], ",")[[1]]),
    sd = as.numeric(strsplit(f[3], ",")[[1]]), corr = as.numeric(f[4]),
    grad = as.numeric(strsplit(f[5], ",")[[1]]), out_sd = as.numeric(f[6]), rtol = as.numeric(f[7])))
}

# The package calls `-` and `*`; make the method visible to its namespace.
registerS3method("Ops", "uncertain", Ops.uncertain)
