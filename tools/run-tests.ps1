# Runs the Rust test suite.
# No protocol logic. No interpretation. No side effects beyond process exit code.

$ErrorActionPreference = "Stop"

cargo test

if ($LASTEXITCODE -ne 0) {
  exit $LASTEXITCODE
}

exit 0
