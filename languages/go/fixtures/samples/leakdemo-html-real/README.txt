Real pkgsite output for languages/go/fixtures/leakdemo (modules example.com/lib and example.com/dep).
Tool: golang.org/x/pkgsite/cmd/pkgsite v0.7.0, built with go1.27.1 (devbox, languages/go/fixtures/leakdemo).
godoc (golang.org/x/tools/cmd/godoc, deprecated) was tried first: it has no module support
and answers 404 for /pkg/example.com/lib/, so it could not be used.

Commands (run from languages/go/fixtures/leakdemo; the pages are saved byte for byte as served):
  GOBIN=<dir> devbox run -- go install golang.org/x/pkgsite/cmd/pkgsite@latest
  devbox run -- <dir>/pkgsite -http=localhost:8087 "$PWD/lib,$PWD/dep"
  curl "http://localhost:8087/example.com/lib"                 > lib.html
  curl "http://localhost:8087/example.com/lib/internal/store"  > store.html
