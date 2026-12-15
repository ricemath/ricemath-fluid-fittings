Will inspect the repository plan and the two reported shadow declarations in go/pages_test.go.
Will keep the fix limited to local test variable names and preserve behavior and public APIs.
Will run the Go checks and the declared project gate, recording outcomes here.
Renamed the two block-local write errors to writeErr; arithmetic, calls, and error handling are unchanged. No baseline entry exists for this Go file, so no baseline edit applies. Go checks and the full gate are running.
