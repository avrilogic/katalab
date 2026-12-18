// Package postgate passes reports to postgate, the operator's inbox for all
// tools (postgate.v1.ReportService, Connect with JSON). It is small enough to
// do without postgate-kit, which would make every build depend on a private
// registry (docu/reports.md).
package postgate

import (
	"bytes"
	"context"
	"encoding/json"
	"fmt"
	"io"
	"net/http"
	"time"

	"katalab/internal/kernel"
	"katalab/internal/report"
)

// Client implements report.Inbox.
type Client struct {
	url, key, version string
	http              *http.Client
}

var _ report.Inbox = (*Client)(nil)

// New returns a client. key is the API key of the tool, version that of this
// build.
func New(url, key, version string) *Client {
	return &Client{url: url, key: key, version: version, http: &http.Client{
		Timeout: 15 * time.Second,
		// The key goes to the address the operator has set, nowhere else.
		CheckRedirect: func(*http.Request, []*http.Request) error { return http.ErrUseLastResponse },
	}}
}

type reporter struct {
	Ref  string `json:"ref,omitempty"`
	Name string `json:"name,omitempty"`
}

type entry struct {
	Name  string `json:"name"`
	Value string `json:"value"`
}

type submit struct {
	RequestID  string    `json:"requestId"`
	Kind       string    `json:"kind"`
	Source     string    `json:"source"`
	Title      string    `json:"title"`
	Text       string    `json:"text"`
	Reporter   *reporter `json:"reporter,omitempty"`
	Client     string    `json:"client"`
	AppVersion string    `json:"appVersion,omitempty"`
	Page       string    `json:"page,omitempty"`
	Browser    string    `json:"browser,omitempty"`
	Context    []entry   `json:"context,omitempty"`
	Screenshot []byte    `json:"screenshot,omitempty"`
}

var kinds = map[report.Kind]string{report.Bug: "KIND_BUG", report.Idea: "KIND_IDEA", report.Question: "KIND_QUESTION"}

// Submit implements report.Inbox.
func (c *Client) Submit(ctx context.Context, r report.Report) (int, error) {
	in := submit{
		RequestID: r.RequestID.String(), Kind: kinds[r.Kind], Source: "SOURCE_PERSON", Title: r.Title, Text: r.Text,
		Client: "web", AppVersion: c.version, Page: r.Page, Browser: r.Agent, Screenshot: r.Screenshot,
	}
	switch {
	case r.Reporter != nil:
		in.Reporter = &reporter{Ref: r.Reporter.String()}
	case r.Contact != "":
		in.Reporter = &reporter{Name: r.Contact}
	}
	if r.Exercise != "" {
		in.Context = append(in.Context, entry{"exercise", r.Exercise})
	}
	if r.LastResult != "" {
		in.Context = append(in.Context, entry{"last result", r.LastResult})
	}
	var out struct {
		Number int `json:"number"`
	}
	return out.Number, c.call(ctx, "SubmitReport", in, &out)
}

// Updates implements report.Inbox.
func (c *Client) Updates(ctx context.Context, after int64) ([]report.Update, error) {
	// 64-bit numbers are strings in the JSON of protobuf.
	in := struct {
		After int64 `json:"after,string"`
		Limit int   `json:"limit"`
	}{after, 100}
	var out struct {
		Updates []struct {
			Seq         int64     `json:"seq,string"`
			Number      int       `json:"number"`
			ReporterRef string    `json:"reporterRef"`
			Text        string    `json:"text"`
			CreatedAt   time.Time `json:"createdAt"`
		} `json:"updates"`
	}
	if err := c.call(ctx, "PullUpdates", in, &out); err != nil {
		return nil, err
	}
	list := make([]report.Update, len(out.Updates))
	for i, u := range out.Updates {
		list[i] = report.Update{Cursor: u.Seq, Number: u.Number, Reporter: u.ReporterRef, Text: u.Text, At: u.CreatedAt}
	}
	return list, nil
}

func (c *Client) call(ctx context.Context, method string, in, out any) error {
	body, err := json.Marshal(in)
	if err != nil {
		return err
	}
	req, err := http.NewRequestWithContext(ctx, http.MethodPost, c.url+"/postgate.v1.ReportService/"+method, bytes.NewReader(body))
	if err != nil {
		return err
	}
	req.Header.Set("Content-Type", "application/json")
	req.Header.Set("Connect-Protocol-Version", "1")
	req.Header.Set("Authorization", "Bearer "+c.key)
	res, err := c.http.Do(req)
	if err != nil {
		return later(err)
	}
	defer res.Body.Close()
	raw, err := io.ReadAll(io.LimitReader(res.Body, 8<<20))
	if err != nil {
		return later(err)
	}
	if res.StatusCode == http.StatusOK {
		return json.Unmarshal(raw, out)
	}
	var e struct{ Code, Message string }
	_ = json.Unmarshal(raw, &e) // a proxy's error page is no JSON
	err = fmt.Errorf("postgate: %s answered %d %s: %.300s", method, res.StatusCode, e.Code, e.Message)
	switch {
	case e.Code == "invalid_argument":
		return kernel.Fail(kernel.Invalid, "the inbox refuses this report: %.300s", e.Message)
	case e.Code == "unavailable", e.Code == "resource_exhausted", e.Code == "deadline_exceeded", res.StatusCode >= 502 && res.StatusCode <= 504:
		return later(err)
	}
	// A wrong key, for instance: the log says why, the person does not read it.
	return err
}

// later says that trying again helps, and keeps the cause for the log.
func later(cause error) error {
	return fmt.Errorf("%w (%w)", kernel.Fail(kernel.Unavailable, "the report could not be sent right now; try again in a moment"), cause)
}
