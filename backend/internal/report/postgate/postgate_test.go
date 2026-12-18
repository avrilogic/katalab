package postgate

import (
	"encoding/json"
	"io"
	"net/http"
	"net/http/httptest"
	"strings"
	"testing"
	"uuid"

	"katalab/internal/kernel"
	"katalab/internal/report"
)

func TestClient(t *testing.T) {
	var path, auth, body string
	status, answer := 200, ""
	srv := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		b, _ := io.ReadAll(r.Body)
		path, auth, body = r.URL.Path, r.Header.Get("Authorization"), string(b)
		if status == http.StatusFound {
			w.Header().Set("Location", "/elsewhere")
		}
		w.WriteHeader(status)
		_, _ = io.WriteString(w, answer)
	}))
	c := New(srv.URL, "pgk_secret", "sha-1234567")
	account := uuid.New()
	r := report.Report{RequestID: uuid.New(), Kind: report.Idea, Title: "t", Text: "x", Page: "/rustlings/if1",
		Exercise: "rustlings/if1", LastResult: "Tests failed", Agent: "Firefox", Screenshot: []byte("\xff\xd8\xff"), Reporter: &account}

	answer = `{"ticketId":"a","number":12,"somethingNew":true}`
	if n, err := c.Submit(t.Context(), r); n != 12 || err != nil {
		t.Fatalf("%d %v", n, err)
	}
	if path != "/postgate.v1.ReportService/SubmitReport" || auth != "Bearer pgk_secret" {
		t.Errorf("%s %s", path, auth)
	}
	var got map[string]any
	if err := json.Unmarshal([]byte(body), &got); err != nil {
		t.Fatal(err)
	}
	for k, want := range map[string]string{"requestId": r.RequestID.String(), "kind": "KIND_IDEA", "source": "SOURCE_PERSON",
		"appVersion": "sha-1234567", "browser": "Firefox", "screenshot": "/9j/"} {
		if got[k] != want {
			t.Errorf("%s: %v, want %s", k, got[k], want)
		}
	}
	if !strings.Contains(body, `"reporter":{"ref":"`+account.String()+`"}`) ||
		!strings.Contains(body, `"context":[{"name":"exercise","value":"rustlings/if1"},{"name":"last result","value":"Tests failed"}]`) {
		t.Error(body)
	}

	answer = `{"updates":[{"seq":"5","kind":"UPDATE_KIND_REPLY","number":12,"reporterRef":"me","text":"Fixed.","createdAt":"2026-12-18T12:00:00Z"}],"cursor":"5"}`
	list, err := c.Updates(t.Context(), 4)
	if err != nil || len(list) != 1 || list[0].Cursor != 5 || list[0].Text != "Fixed." || list[0].At.Hour() != 12 {
		t.Errorf("%+v %v", list, err)
	}
	if !strings.Contains(body, `"after":"4"`) {
		t.Error(body)
	}

	for _, x := range []struct {
		status int
		answer string
		kind   kernel.Kind // 0: a fault
	}{
		{400, `{"code":"invalid_argument","message":"title: too long"}`, kernel.Invalid},
		{429, `{"code":"resource_exhausted"}`, kernel.Unavailable},
		{503, `<html>`, kernel.Unavailable},
		{401, `{"code":"unauthenticated"}`, 0},
		{302, ``, 0},
	} {
		status, answer = x.status, x.answer
		_, err := c.Submit(t.Context(), r)
		if err == nil || x.kind != 0 && !kernel.Is(err, x.kind) || x.kind == 0 && (kernel.Is(err, kernel.Invalid) || kernel.Is(err, kernel.Unavailable)) {
			t.Errorf("%d: %v", x.status, err)
		}
		if err != nil && strings.Contains(err.Error(), "pgk_") {
			t.Errorf("the key is in the error: %v", err)
		}
	}
	srv.Close()
	if _, err := c.Submit(t.Context(), r); !kernel.Is(err, kernel.Unavailable) {
		t.Errorf("unreachable: %v", err)
	}
}
