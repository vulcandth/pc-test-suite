#!/usr/bin/env bash
# Execute all separate tests. Report each result in the job summary.
set -euo pipefail
mkdir -p .local
export PC_ARTIFACTS="${PC_ARTIFACTS:-artifacts}"
# Each run has a permanent log in its run directory. Keep the last script
# output at the usual path without mixing two simultaneous checks.
log=$(mktemp .local/regressions.XXXXXXXX)
trap 'mv -- "$log" .local/regressions.log' EXIT
status=0
cargo regressions >"$log" 2>&1 || status=$?
cat "$log"

# A build error and an incomplete test run must stop the job.
if ! grep -Eq '^test result: (ok|FAILED)\. [0-9]+ passed' "$log" ||
   ! grep -Eq '^test [^ ]+ \.\.\. (ok|FAILED)' "$log"; then
    echo 'The test list is empty or the run did not finish.' >&2
    exit 1
fi
if (( status != 0 )) && ! grep -q '^test result: FAILED' "$log"; then
    exit "$status"
fi

{
    echo '### Separate regression tests'
    echo
    echo 'A failure shows a difference from the expected rule. Check each new result.'
    echo
    echo '| Test | Result |'
    echo '| --- | --- |'
    awk '/^test [^ ]+ \.\.\. (ok|FAILED)/ { printf "| `%s` | %s |\n", $2, $4 }' "$log"
} >>"${GITHUB_STEP_SUMMARY:-/dev/stdout}"

if (( status != 0 )); then
    echo "::warning::Some separate tests failed. See the job summary and the failure files."
fi

# Compare the report with the actual tests on this game commit.
cargo coverage --regressions "$log"
cargo coverage --artifacts "$log" "$PC_ARTIFACTS"
