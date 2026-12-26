# Replays the results of the C library for every case of the repository fixtures.
# The file named by RICEMATH_FLUID_FITTINGS_RESULTS has one line per case.

names_in_order <- c(
  "cv_to_kv", "kv_to_cv", "k_to_kv", "kv_to_k", "k_to_cv", "cv_to_k",
  "change_k_basis", "pressure_drop", "k_from_pressure_drop", "expansion_sudden",
  "entrance_sharp", "exit_normal", "entrance_rounded", "entrance_angled",
  "entrance_beveled", "entrance_distance", "contraction_sudden",
  "contraction_rounded", "contraction_conical", "diffuser_conical",
  "bend_rounded", "bend_miter", "orifice_expansibility", "orifice_pressure_loss",
  "orifice_loss_coefficient", "isa_1932_nozzle_coefficient",
  "long_radius_nozzle_coefficient", "venturi_nozzle_coefficient",
  "nozzle_expansibility", "orifice_coefficient", "mass_flow",
  "differential_pressure", "contraction_beveled", "diffuser_curved",
  "diffuser_pipe_reducer", "entrance_beveled_orifice",
  "orifice_quarter_circle_coefficient", "orifice_coefficient_from_loss"
)

# docs/withdrawn.txt names the withdrawn functions; their rows may be missing from the file.
withdrawn_path <- function() {
  for (p in c("docs/withdrawn.txt", "../docs/withdrawn.txt", "../../docs/withdrawn.txt",
              "../../../docs/withdrawn.txt", "../../../../docs/withdrawn.txt")) {
    if (file.exists(p)) return(p)
  }
  stop("docs/withdrawn.txt not found")
}
withdrawn_lines <- sub("\t.*$", "", readLines(withdrawn_path()))
withdrawn_whole <- withdrawn_lines[!grepl("[", withdrawn_lines, fixed = TRUE)]
withdrawn_meter <- unique(sub("\\[.*$", "", withdrawn_lines[grepl("[", withdrawn_lines, fixed = TRUE)]))
is_withdrawn <- function(name, args) {
  name %in% withdrawn_whole ||
    (name %in% withdrawn_meter && length(args) > 0L && args[[1L]] %in% c(3, 4, 5))
}

from_bits <- function(hex) {
  bytes <- as.raw(strtoi(substring(hex, seq(1L, 15L, 2L), seq(2L, 16L, 2L)), 16L))
  readBin(bytes, "double", endian = "big")
}

to_bits <- function(x) {
  paste(as.character(writeBin(x, raw(), endian = "big")), collapse = "")
}

read_rows <- function() {
  path <- Sys.getenv("RICEMATH_FLUID_FITTINGS_RESULTS")
  if (!nzchar(path)) {
    skip("RICEMATH_FLUID_FITTINGS_RESULTS is not set")
  }
  lines <- readLines(path)
  end <- lines[length(lines)]
  expect_match(end, "^END [0-9]+$")
  list(rows = lines[-length(lines)], declared = as.integer(sub("^END ", "", end)))
}

test_that("every f64 case agrees with the C library results", {
  data <- read_rows()
  differences <- character()
  replayed <- 0L
  seen <- character()
  for (line in data$rows) {
    f <- strsplit(line, "\t", fixed = TRUE)[[1L]]
    expect_length(f, 8L)
    if (f[2L] != "f64") next
    name <- names_in_order[as.integer(f[3L]) + 1L]
    args <- if (f[5L] == "-") list() else lapply(strsplit(f[5L], ",", fixed = TRUE)[[1L]], from_bits)
    if (is_withdrawn(name, args)) next
    got_status <- 0L
    got_bits <- "-"
    got_field <- "-"
    outcome <- tryCatch(do.call(name, args), ricemathfluidfittings_error = function(e) e)
    if (inherits(outcome, "ricemathfluidfittings_error")) {
      got_status <- outcome$status
      got_field <- if (nzchar(outcome$field)) outcome$field else "-"
    } else {
      got_bits <- to_bits(outcome)
    }
    replayed <- replayed + 1L
    seen <- union(seen, name)
    if (got_status != as.integer(f[7L]) || got_bits != f[6L] || got_field != f[8L]) {
      differences <- c(differences, sprintf("%s %s: C %s %s %s; R %d %s %s", f[4L], name,
                                            f[7L], f[6L], f[8L], got_status, got_bits, got_field))
    }
  }
  expect_equal(head(differences, 5L), character())
  expect_gt(replayed, 0L)
  expect_setequal(seen, setdiff(names_in_order, withdrawn_whole))
})

test_that("the replay file ends with a count that matches its lines", {
  data <- read_rows()
  expect_equal(length(data$rows), data$declared)
})
