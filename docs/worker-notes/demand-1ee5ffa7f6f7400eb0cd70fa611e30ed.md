FINITEMATH-GO-8: read the document test files through os.DirFS (gosec G304)

- Fix the one review finding: gosec G304 on os.ReadFile(path) in go/docs_test.go.
- How: read through fs.ReadFile(os.DirFS(".."), name), no lint suppression.
- Edit made. tools/gate.sh and the focused `go test` were refused by the permission mode; not retried.
- Not run here: the focused tests, golangci-lint, tools/gate.sh. The factory gate must prove the fix.

Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
