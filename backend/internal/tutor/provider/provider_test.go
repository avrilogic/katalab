package provider

import (
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"net/http"
	"net/http/httptest"
	"strings"
	"testing"
	"time"

	"katalab/internal/tutor"
)

// serve plays a provider that answers with these lines of a stream.
func serve(t *testing.T, status int, seen *http.Request, body *map[string]any, lines ...string) string {
	t.Helper()
	s := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if seen != nil {
			*seen = *r
		}
		if body != nil {
			_ = json.NewDecoder(r.Body).Decode(body)
		}
		if status != 200 {
			w.Header().Set("Content-Type", "application/json")
		} else {
			w.Header().Set("Content-Type", "text/event-stream")
		}
		w.WriteHeader(status)
		for _, l := range lines {
			_, _ = io.WriteString(w, l)
			w.(http.Flusher).Flush()
		}
	}))
	t.Cleanup(s.Close)
	return s.URL
}

func event(name, data string) string { return fmt.Sprintf("event: %s\ndata: %s\n\n", name, data) }

var claude = []string{
	event("message_start", `{"type":"message_start","message":{"id":"m","type":"message","role":"assistant","model":"x","content":[],"stop_reason":null,"stop_sequence":null,"usage":{"input_tokens":10,"cache_creation_input_tokens":20,"cache_read_input_tokens":30,"output_tokens":1}}}`),
	event("content_block_start", `{"type":"content_block_start","index":0,"content_block":{"type":"thinking","thinking":"","signature":""}}`),
	event("content_block_delta", `{"type":"content_block_delta","index":0,"delta":{"type":"thinking_delta","thinking":"secret thoughts"}}`),
	event("content_block_stop", `{"type":"content_block_stop","index":0}`),
	event("content_block_start", `{"type":"content_block_start","index":1,"content_block":{"type":"text","text":""}}`),
	event("content_block_delta", `{"type":"content_block_delta","index":1,"delta":{"type":"text_delta","text":"Look "}}`),
	event("content_block_delta", `{"type":"content_block_delta","index":1,"delta":{"type":"text_delta","text":"at [[3]]."}}`),
	event("content_block_stop", `{"type":"content_block_stop","index":1}`),
	event("message_delta", `{"type":"message_delta","delta":{"stop_reason":"end_turn","stop_sequence":null},"usage":{"output_tokens":40}}`),
	event("message_stop", `{"type":"message_stop"}`),
}

func data(s string) string { return "data: " + s + "\n\n" }

var chat = []string{
	": a comment\n\n",
	data(`{"choices":[{"delta":{"role":"assistant","content":""},"finish_reason":null}]}`),
	data(`{"choices":[{"delta":{"content":"Look "},"finish_reason":null}]}`),
	data(`{"choices":[{"delta":{"content":"at [[3]]."},"finish_reason":null}]}`),
	data(`{"choices":[{"delta":{},"finish_reason":"stop"}]}`),
	data(`{"choices":[],"usage":{"prompt_tokens":40,"completion_tokens":40,"prompt_tokens_details":{"cached_tokens":30}}}`),
	data("[DONE]"),
}

func call(kind tutor.Kind, url string) tutor.Call {
	return tutor.Call{
		Kind: kind, URL: url, Key: "sk-test-key", Model: "a-model", Effort: "low", MaxOutput: 500, System: "rules",
		Turns: []tutor.Turn{{Text: "one"}, {Answer: true, Text: "two"}, {Text: "three"}},
	}
}

func ask(ctx context.Context, c tutor.Call) (said string, used tutor.Tokens, known bool, err error) {
	var b strings.Builder
	used, known, err = New().Answer(ctx, c, func(w string) error { b.WriteString(w); return nil })
	return b.String(), used, known, err
}

func TestAnthropic(t *testing.T) {
	var r http.Request
	var body map[string]any
	// What is in the environment must not count.
	t.Setenv("ANTHROPIC_API_KEY", "sk-of-the-environment")
	t.Setenv("ANTHROPIC_BASE_URL", "http://127.0.0.1:1")
	said, used, known, err := ask(t.Context(), call(tutor.Anthropic, serve(t, 200, &r, &body, claude...)))
	if err != nil || !known || said != "Look at [[3]]." || used != (tutor.Tokens{Input: 10, CacheWrite: 20, Cached: 30, Output: 40}) {
		t.Errorf("%q %+v %v %v", said, used, known, err)
	}
	if r.URL.Path != "/v1/messages" || r.Header.Get("Authorization") != "Bearer sk-test-key" {
		t.Error(r.URL, r.Header)
	}
	effort := body["output_config"].(map[string]any)["effort"]
	if body["model"] != "a-model" || body["max_tokens"] != 500.0 || effort != "low" || len(body["messages"].([]any)) != 3 || body["tools"] != nil {
		t.Errorf("%+v", body)
	}
}

func TestOpenAI(t *testing.T) {
	var r http.Request
	var body map[string]any
	said, used, known, err := ask(t.Context(), call(tutor.OpenAI, serve(t, 200, &r, &body, chat...)+"/v1"))
	if err != nil || !known || said != "Look at [[3]]." || used != (tutor.Tokens{Input: 10, Cached: 30, Output: 40}) {
		t.Errorf("%q %+v %v %v", said, used, known, err)
	}
	if r.URL.Path != "/v1/chat/completions" || r.Header.Get("Authorization") != "Bearer sk-test-key" {
		t.Error(r.URL, r.Header)
	}
	if body["max_tokens"] != 500.0 || body["stream"] != true || len(body["messages"].([]any)) != 4 {
		t.Errorf("%+v", body)
	}
}

func TestWhatGoesWrong(t *testing.T) {
	for _, kind := range []tutor.Kind{tutor.Anthropic, tutor.OpenAI} {
		good := map[tutor.Kind][]string{tutor.Anthropic: claude, tutor.OpenAI: chat}[kind]

		_, used, known, err := ask(t.Context(), call(kind, serve(t, 401, nil, nil, `{"error":{"type":"authentication_error","message":"the key sk-test-key is wrong"}}`)))
		if err == nil || known || used != (tutor.Tokens{}) || strings.Contains(err.Error(), "sk-test-key") || !strings.Contains(err.Error(), "is wrong") {
			t.Errorf("%s, refused: %v %v", kind, known, err)
		}

		// The connection ends in the middle: the words stay, the usage is unknown.
		said, _, known, err := ask(t.Context(), call(kind, serve(t, 200, nil, nil, good[:len(good)-4]...)))
		if err == nil || known || !strings.HasPrefix(said, "Look") {
			t.Errorf("%s, broken off: %q %v %v", kind, said, known, err)
		}

		// Whoever listens has had enough.
		enough := errors.New("enough")
		_, known, err = New().Answer(t.Context(), call(kind, serve(t, 200, nil, nil, good...)), func(string) error { return enough })
		if !errors.Is(err, enough) || known {
			t.Errorf("%s, stopped: %v %v", kind, known, err)
		}

		// A server that does not keep to the limit.
		short := call(kind, serve(t, 200, nil, nil, good...))
		short.MaxOutput = 0
		if _, _, _, err = ask(t.Context(), short); !errors.Is(err, errTooLong) {
			t.Errorf("%s, too long: %v", kind, err)
		}

		// A redirect would carry the key elsewhere.
		elsewhere := serve(t, 200, nil, nil, good...)
		moved := httptest.NewServer(http.RedirectHandler(elsewhere, http.StatusTemporaryRedirect))
		if said, _, _, err := ask(t.Context(), call(kind, moved.URL)); err == nil || said != "" {
			t.Errorf("%s followed a redirect", kind)
		}
		moved.Close()
	}
}

func TestSilence(t *testing.T) {
	stuck := make(chan struct{})
	s := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, _ *http.Request) {
		w.Header().Set("Content-Type", "text/event-stream")
		w.(http.Flusher).Flush()
		<-stuck
	}))
	defer s.Close()
	defer close(stuck)
	c := New()
	c.patience = 100 * time.Millisecond
	for _, kind := range []tutor.Kind{tutor.Anthropic, tutor.OpenAI} {
		start := time.Now()
		_, known, err := c.Answer(t.Context(), call(kind, s.URL), func(string) error { return nil })
		if err == nil || known || !strings.Contains(err.Error(), "took too long") || time.Since(start) > 5*time.Second {
			t.Errorf("%s: %v %v after %s", kind, known, err, time.Since(start))
		}
	}
}
