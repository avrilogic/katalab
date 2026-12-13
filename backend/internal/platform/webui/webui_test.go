package webui

import (
	"net/http/httptest"
	"strings"
	"testing"
	"testing/fstest"
)

func TestHandler(t *testing.T) {
	h := Handler(fstest.MapFS{
		"index.html":              {Data: []byte("the app")},
		"favicon.svg":             {Data: []byte("<svg/>")},
		"_app/immutable/chunk.js": {Data: []byte("js")},
	})
	for path, want := range map[string]struct {
		code  int
		body  string
		cache string
	}{
		"/":                        {200, "the app", "no-cache"},
		"/rustlings/if1":           {200, "the app", "no-cache"},
		"/../../etc/passwd":        {400, "invalid URL path", ""},
		"/favicon.svg":             {200, "<svg/>", ""},
		"/_app/immutable/chunk.js": {200, "js", "public, max-age=31536000, immutable"},
		"/_app/immutable/old.js":   {404, "404 page not found\n", ""},
	} {
		w := httptest.NewRecorder()
		h.ServeHTTP(w, httptest.NewRequest("GET", path, nil))
		if w.Code != want.code || strings.TrimSpace(w.Body.String()) != strings.TrimSpace(want.body) || w.Header().Get("Cache-Control") != want.cache {
			t.Errorf("%s: %d %q %q", path, w.Code, w.Body, w.Header().Get("Cache-Control"))
		}
	}
}

func TestCompressed(t *testing.T) {
	h := Handler(fstest.MapFS{
		"index.html": {Data: []byte("the app")}, "_app/a.js": {Data: []byte("js")}, "_app/a.js.br": {Data: []byte("packed")},
	})
	for accept, want := range map[string]string{"gzip, deflate, br": "packed", "gzip": "js", "": "js"} {
		w, r := httptest.NewRecorder(), httptest.NewRequest("GET", "/_app/a.js", nil)
		r.Header.Set("Accept-Encoding", accept)
		h.ServeHTTP(w, r)
		if w.Body.String() != want || !strings.HasPrefix(w.Header().Get("Content-Type"), "text/javascript") || (w.Header().Get("Content-Encoding") == "br") != (want == "packed") {
			t.Errorf("%q: %q %v", accept, w.Body, w.Header())
		}
	}
}
