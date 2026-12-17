// Package docker makes sandboxes: containers under gVisor, in a Docker
// daemon that exists for nothing else (docker/sandbox-host).
package docker

import (
	"context"
	"crypto/rand"
	"errors"
	"fmt"
	"io"
	"strings"
	"sync"
	"time"

	"github.com/containerd/errdefs"
	"github.com/moby/moby/api/pkg/stdcopy"
	"github.com/moby/moby/api/types/container"
	"github.com/moby/moby/client"

	"katalab/internal/check"
)

// Image is what the sandbox host imports at its start.
const Image = "katalab-sandbox:current"

// runtime is named in every start. Without it the start fails; it never
// falls back to a container on the host's kernel.
const runtime = "runsc"

const label = "katalab.runner"

// Limits of one sandbox.
type Limits struct {
	Memory    int64 // bytes
	CPUs      float64
	Processes int64
	Disk      int64 // bytes, of /tmp; counts as memory too
}

// Sandboxes implements check.Sandboxes.
type Sandboxes struct {
	docker *client.Client
	limits Limits
	runner string
}

var _ check.Sandboxes = (*Sandboxes)(nil)

// New connects to the daemon at host (unix:///…). runner names this runner,
// so that it only cleans up after itself.
func New(host, runner string, limits Limits) (*Sandboxes, error) {
	c, err := client.New(client.WithHost(host))
	if err != nil {
		return nil, err
	}
	return &Sandboxes{docker: c, limits: limits, runner: runner}, nil
}

func (s *Sandboxes) mine() client.ContainerListOptions {
	return client.ContainerListOptions{All: true, Filters: client.Filters{}.Add("label", label+"="+s.runner)}
}

// Count implements check.Sandboxes.
func (s *Sandboxes) Count(ctx context.Context) (int, error) {
	list, err := s.docker.ContainerList(ctx, s.mine())
	return len(list.Items), err
}

// Clean removes sandboxes that are older than any job can be: what an
// earlier life of this runner left behind, or a failed Remove.
func (s *Sandboxes) Clean(ctx context.Context, age time.Duration) error {
	list, err := s.docker.ContainerList(ctx, s.mine())
	if err != nil {
		return err
	}
	for _, c := range list.Items {
		if time.Since(time.Unix(c.Created, 0)) < age {
			continue
		}
		err = errors.Join(err, (&sandbox{s.docker, c.ID}).Remove())
	}
	return err
}

// Prove starts a sandbox and returns the kernel it sees, which must be
// gVisor's.
func (s *Sandboxes) Prove(ctx context.Context) (string, error) {
	box, err := s.Start(ctx)
	if err != nil {
		return "", err
	}
	out, err := box.Run(ctx, check.Command{Args: []string{"cat", "/proc/version"}, MaxOutput: 1 << 10})
	if err = errors.Join(err, box.Remove()); err != nil {
		return "", err
	}
	kernel := strings.TrimSpace(string(out.Output))
	if out.ExitCode != 0 || !strings.Contains(kernel, "gvisor") {
		return "", fmt.Errorf("the sandbox does not run under gVisor but under %q", kernel)
	}
	return kernel, nil
}

// Start implements check.Sandboxes.
func (s *Sandboxes) Start(ctx context.Context) (check.Sandbox, error) {
	// Not cancelled together with the caller: the daemon would go on, and the
	// container would appear after it was removed.
	caller := ctx
	ctx, cancel := context.WithTimeout(context.WithoutCancel(ctx), 30*time.Second)
	defer cancel()
	box := &sandbox{s.docker, "kl-" + strings.ToLower(rand.Text())}
	_, err := s.docker.ContainerCreate(ctx, client.ContainerCreateOptions{
		Name: box.id,
		Config: &container.Config{
			Image: Image, User: "65534:65534", WorkingDir: "/tmp",
			// Ends by itself, should the runner die for good.
			Entrypoint: []string{"sleep", "600"},
			Labels:     map[string]string{label: s.runner},
			Env: []string{
				"HOME=/tmp", "TMPDIR=/tmp", "LANG=C.UTF-8",
				// As clings.py sets them; leaks are found by its own header.
				"ASAN_OPTIONS=abort_on_error=1:halt_on_error=1:detect_leaks=0:print_summary=1:verbosity=0",
				"UBSAN_OPTIONS=halt_on_error=1:print_summary=1:verbosity=0",
			},
		},
		HostConfig: &container.HostConfig{
			Runtime: runtime, NetworkMode: "none", IpcMode: "none", ReadonlyRootfs: true,
			CapDrop: []string{"ALL"}, SecurityOpt: []string{"no-new-privileges"},
			Tmpfs: map[string]string{"/tmp": fmt.Sprintf("rw,exec,nosuid,nodev,mode=1777,size=%d", s.limits.Disk)},
			Resources: container.Resources{
				Memory: s.limits.Memory, MemorySwap: s.limits.Memory, // no swap
				NanoCPUs: int64(s.limits.CPUs * 1e9), PidsLimit: &s.limits.Processes,
			},
		},
	})
	if err == nil {
		_, err = s.docker.ContainerStart(ctx, box.id, client.ContainerStartOptions{})
	}
	if err == nil {
		err = caller.Err()
	}
	if err != nil {
		return nil, errors.Join(fmt.Errorf("start sandbox: %w", err), box.Remove())
	}
	return box, nil
}

type sandbox struct {
	docker *client.Client
	id     string
}

// Remove implements check.Sandbox.
func (b *sandbox) Remove() error {
	ctx, cancel := context.WithTimeout(context.Background(), 20*time.Second)
	defer cancel()
	_, err := b.docker.ContainerRemove(ctx, b.id, client.ContainerRemoveOptions{Force: true, RemoveVolumes: true})
	if errdefs.IsNotFound(err) {
		return nil
	}
	return err
}

// state returns whether the sandbox still runs and whether it ran out of
// memory.
func (b *sandbox) state(ctx context.Context) (running, oom bool, err error) {
	c, err := b.docker.ContainerInspect(ctx, b.id, client.ContainerInspectOptions{})
	if err != nil || c.Container.State == nil {
		return false, false, err
	}
	return c.Container.State.Running, c.Container.State.OOMKilled, nil
}

// OutOfMemory implements check.Sandbox. Docker notes a kill for memory a
// little after the process has died; measured on 2026-12-17, one in six
// checks came too early. So a killed command gets up to a second.
func (b *sandbox) OutOfMemory(ctx context.Context, killed bool) (bool, error) {
	for try := 0; ; try++ {
		_, oom, err := b.state(ctx)
		if oom || err != nil || !killed || try == 20 {
			return oom, err
		}
		select {
		case <-ctx.Done():
			return false, ctx.Err()
		case <-time.After(50 * time.Millisecond):
		}
	}
}

// Run implements check.Sandbox. Giving up a command does not end it; Remove
// does.
func (b *sandbox) Run(ctx context.Context, c check.Command) (check.Outcome, error) {
	start := time.Now()
	out := limited{max: c.MaxOutput}
	code, err := b.exec(ctx, c, &out)
	res := check.Outcome{ExitCode: code, Duration: time.Since(start)}
	res.Output, res.Overflow = out.result()
	if ctx.Err() != nil {
		return res, ctx.Err()
	}
	if res.Overflow {
		return res, nil
	}
	if err != nil {
		// A program can bring down its own sandbox, by memory or processes.
		// That is its failure, not ours.
		if running, _, serr := b.state(ctx); serr == nil && !running {
			res.ExitCode = -1
			return res, nil
		}
	}
	return res, err
}

func (b *sandbox) exec(ctx context.Context, c check.Command, out io.Writer) (int, error) {
	e, err := b.docker.ExecCreate(ctx, b.id, client.ExecCreateOptions{
		Cmd: c.Args, AttachStdin: c.Stdin != nil, AttachStdout: true, AttachStderr: true,
	})
	if err != nil {
		return -1, err
	}
	conn, err := b.docker.ExecAttach(ctx, e.ID, client.ExecAttachOptions{})
	if err != nil {
		return -1, err
	}
	defer conn.Close()
	// Reading knows no context, so its end closes the connection.
	defer context.AfterFunc(ctx, conn.Close)()
	if c.Stdin != nil {
		go func() {
			_, _ = conn.Conn.Write(c.Stdin)
			_ = conn.CloseWrite()
		}()
	}
	if _, err := stdcopy.StdCopy(out, out, conn.Reader); err != nil {
		return -1, err
	}
	// The output ends a moment before the exit code is known.
	for {
		i, err := b.docker.ExecInspect(ctx, e.ID, client.ExecInspectOptions{})
		if err != nil {
			return -1, err
		}
		if !i.Running {
			return i.ExitCode, nil
		}
		select {
		case <-ctx.Done():
			return -1, ctx.Err()
		case <-time.After(5 * time.Millisecond):
		}
	}
}

var errTooMuch = errors.New("too much output")

// limited keeps the first max bytes and fails after them.
type limited struct {
	mu   sync.Mutex
	buf  []byte
	max  int
	over bool
}

func (l *limited) Write(p []byte) (int, error) {
	l.mu.Lock()
	defer l.mu.Unlock()
	if room := l.max - len(l.buf); len(p) > room {
		l.buf, l.over = append(l.buf, p[:room]...), true
		return 0, errTooMuch
	}
	l.buf = append(l.buf, p...)
	return len(p), nil
}

func (l *limited) result() ([]byte, bool) {
	l.mu.Lock()
	defer l.mu.Unlock()
	return l.buf, l.over
}
