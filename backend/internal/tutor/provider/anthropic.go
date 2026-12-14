package provider

import (
	"context"
	"errors"
	"fmt"

	"github.com/anthropics/anthropic-sdk-go/v2"
	"github.com/anthropics/anthropic-sdk-go/v2/option"

	"katalab/internal/tutor"
)

func (c Client) anthropic(ctx context.Context, call tutor.Call, words func(string) error) (used tutor.Tokens, known bool, err error) {
	client := anthropic.NewClient(
		// Nothing from the environment: what counts is what an admin entered.
		option.WithoutEnvironmentDefaults(),
		option.WithBaseURL(call.URL),
		option.WithAPIKey(call.Key),
		option.WithHTTPClient(c.http),
		option.WithMaxRetries(1),
	)
	params := anthropic.MessageNewParams{
		Model:     call.Model,
		MaxTokens: int64(call.MaxOutput),
		System:    []anthropic.TextBlockParam{{Text: call.System, CacheControl: anthropic.NewCacheControlEphemeralParam()}},
	}
	// Thinking is left as the model does it by itself; effort says how much.
	if call.Effort != "" {
		params.OutputConfig.Effort = anthropic.OutputConfigEffort(call.Effort)
	}
	for _, t := range call.Turns {
		block := anthropic.NewTextBlock(t.Text)
		if t.Answer {
			params.Messages = append(params.Messages, anthropic.NewAssistantMessage(block))
		} else {
			params.Messages = append(params.Messages, anthropic.NewUserMessage(block))
		}
	}

	stream := client.Messages.NewStreaming(ctx, params)
	defer stream.Close()
	var stop anthropic.StopReason
	for stream.Next() {
		switch e := stream.Current().AsAny().(type) {
		case anthropic.MessageStartEvent:
			u := e.Message.Usage
			used = tutor.Tokens{Input: u.InputTokens, CacheWrite: u.CacheCreationInputTokens, Cached: u.CacheReadInputTokens}
		case anthropic.ContentBlockDeltaEvent:
			if d, ok := e.Delta.AsAny().(anthropic.TextDelta); ok && d.Text != "" {
				if err := words(d.Text); err != nil {
					return used, false, err
				}
			}
		case anthropic.MessageDeltaEvent:
			// The last word about the usage: the sum of the whole answer.
			used.Output, known, stop = e.Usage.OutputTokens, true, e.Delta.StopReason
		}
	}
	if err := stream.Err(); err != nil {
		return used, known, err
	}
	switch {
	case !known:
		return used, false, errors.New("the answer broke off")
	case stop == anthropic.StopReasonRefusal:
		return used, true, errors.New("the provider's safety check declined this question")
	case stop == anthropic.StopReasonMaxTokens:
		return used, true, errors.New("the answer reached its longest length")
	case stop != anthropic.StopReasonEndTurn && stop != anthropic.StopReasonStopSequence:
		return used, true, fmt.Errorf("the answer ended with %q", stop)
	}
	return used, true, nil
}
