package webhook_test

import (
	"context"
	"encoding/json"
	"net/http"
	"net/http/httptest"
	"testing"
	"uuid"

	"katalab/internal/notice"
	"katalab/internal/notice/webhook"
)

func TestSend(t *testing.T) {
	var got struct{ ID, Title, Text string }
	var key string
	mux := http.NewServeMux()
	mux.HandleFunc("POST /ok", func(_ http.ResponseWriter, r *http.Request) {
		key = r.Header.Get("Idempotency-Key")
		_ = json.NewDecoder(r.Body).Decode(&got)
	})
	mux.HandleFunc("POST /broken", func(w http.ResponseWriter, _ *http.Request) { w.WriteHeader(500) })
	mux.HandleFunc("POST /moved", func(w http.ResponseWriter, r *http.Request) { http.Redirect(w, r, "/ok", 307) })
	srv := httptest.NewServer(mux)
	defer srv.Close()

	m := notice.Message{ID: uuid.NewV7(), Title: "T", Text: "x"}
	for path, want := range map[string]string{
		"/ok": "", "/broken": "the webhook answered 500", "/moved": "the webhook answered 307",
	} {
		m.URL = srv.URL + path
		var text string
		if err := webhook.New().Send(context.Background(), m); err != nil {
			text = err.Error()
		}
		if text != want {
			t.Errorf("%s: %q, want %q", path, text, want)
		}
	}
	if got.ID != m.ID.String() || got.Title != "T" || got.Text != "x" || key != m.ID.String() {
		t.Errorf("received %+v with key %q", got, key)
	}
	m.URL = "http://127.0.0.1:1/"
	if err := webhook.New().Send(context.Background(), m); err == nil || err.Error() != "the webhook could not be reached" {
		t.Errorf("nobody listens: %v", err)
	}
}
