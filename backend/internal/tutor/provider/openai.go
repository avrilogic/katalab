package provider

import (
	"bufio"
	"bytes"
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"net/http"
	"net/url"
	"strings"

	"katalab/internal/tutor"
)

type chatMessage struct {
	Role    string `json:"role"`
	Content string `json:"content"`
}

type chatRequest struct {
	Model    string        `json:"model"`
	Messages []chatMessage `json:"messages"`
	Stream   bool          `json:"stream"`
	Options  struct {
		Usage bool `json:"include_usage"`
	} `json:"stream_options"`
	Effort string `json:"reasoning_effort,omitempty"`
	// OpenAI knows the second name only, most others the first one only.
	MaxTokens           int `json:"max_tokens,omitempty"`
	MaxCompletionTokens int `json:"max_completion_tokens,omitempty"`
}

type chatChunk struct {
	Choices []struct {
		Delta struct {
			Content string `json:"content"`
		} `json:"delta"`
		Finish string `json:"finish_reason"`
	} `json:"choices"`
	Usage *struct {
		Prompt     int64 `json:"prompt_tokens"`
		Completion int64 `json:"completion_tokens"`
		Details    struct {
			Cached int64 `json:"cached_tokens"`
		} `json:"prompt_tokens_details"`
	} `json:"usage"`
	Error *struct {
		Message string `json:"message"`
	} `json:"error"`
}

// openai asks over POST <url>/chat/completions.
func (c Client) openai(ctx context.Context, call tutor.Call, words func(string) error) (used tutor.Tokens, known bool, err error) {
	ask := chatRequest{Model: call.Model, Stream: true, Effort: call.Effort, Messages: []chatMessage{{"system", call.System}}}
	ask.Options.Usage = true
	if u, err := url.Parse(call.URL); err == nil && u.Hostname() == "api.openai.com" {
		ask.MaxCompletionTokens = call.MaxOutput
	} else {
		ask.MaxTokens = call.MaxOutput
	}
	for _, t := range call.Turns {
		role := "user"
		if t.Answer {
			role = "assistant"
		}
		ask.Messages = append(ask.Messages, chatMessage{role, t.Text})
	}
	body, err := json.Marshal(ask)
	if err != nil {
		return used, false, err
	}
	req, err := http.NewRequestWithContext(ctx, http.MethodPost, call.URL+"/chat/completions", bytes.NewReader(body))
	if err != nil {
		return used, false, err
	}
	req.Header.Set("Content-Type", "application/json")
	// Empty, so it is not sent: it lets Go try once more on a fresh connection
	// if the server has just closed the one that was kept.
	req.Header["Idempotency-Key"] = []string{}
	if call.Key != "" {
		req.Header.Set("Authorization", "Bearer "+call.Key)
	}
	res, err := c.http.Do(req)
	if err != nil {
		return used, false, err
	}
	defer res.Body.Close()
	if res.StatusCode != http.StatusOK {
		why, _ := io.ReadAll(io.LimitReader(res.Body, 2000))
		var e chatChunk
		if json.Unmarshal(why, &e) == nil && e.Error != nil {
			why = []byte(e.Error.Message)
		}
		return used, false, fmt.Errorf("status %d: %s", res.StatusCode, why)
	}

	finish := ""
	lines := bufio.NewScanner(res.Body)
	lines.Buffer(nil, 1<<20)
	for lines.Scan() {
		data, ok := strings.CutPrefix(lines.Text(), "data:")
		if data = strings.TrimSpace(data); !ok || data == "" {
			continue
		}
		if data == "[DONE]" {
			break
		}
		var chunk chatChunk
		if err := json.Unmarshal([]byte(data), &chunk); err != nil {
			return used, known, fmt.Errorf("the provider sent something else than announced: %w", err)
		}
		if chunk.Error != nil {
			return used, known, errors.New(chunk.Error.Message)
		}
		if u := chunk.Usage; u != nil {
			used, known = tutor.Tokens{Input: max(0, u.Prompt-u.Details.Cached), Cached: u.Details.Cached, Output: u.Completion}, true
		}
		if len(chunk.Choices) == 0 {
			continue
		}
		if f := chunk.Choices[0].Finish; f != "" {
			finish = f
		}
		if w := chunk.Choices[0].Delta.Content; w != "" {
			if err := words(w); err != nil {
				return used, false, err
			}
		}
	}
	if err := lines.Err(); err != nil {
		return used, false, err
	}
	switch finish {
	case "stop":
		return used, known, nil
	case "":
		return used, known, errors.New("the answer broke off")
	case "length":
		return used, known, errors.New("the answer reached its longest length")
	case "content_filter":
		return used, known, errors.New("the provider's safety check declined this question")
	}
	return used, known, fmt.Errorf("the answer ended with %q", finish)
}
