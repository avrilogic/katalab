package config

import (
	"errors"
	"fmt"
	"os"
	"strconv"
	"time"
)

// Runner holds every setting of katalab-runner; docu/configuration.md
// describes them.
type Runner struct {
	Addr, Token, DockerHost, Name string
	Capacity                      int
	MemoryMB, DiskMB, OutputKB    int
	Processes                     int
	CPUs                          float64
	BuildTime, RunTime            time.Duration
}

// RunnerFromEnv reads the process environment.
func RunnerFromEnv() (Runner, error) { return LoadRunner(os.Getenv) }

// LoadRunner reads KATALAB_RUNNER_* variables through get.
func LoadRunner(get func(string) string) (Runner, error) {
	var errs []error
	text := func(name, def string) string {
		if v := get("KATALAB_RUNNER_" + name); v != "" {
			return v
		}
		return def
	}
	number := func(name string, def, low, high float64) float64 {
		v, err := strconv.ParseFloat(text(name, fmt.Sprint(def)), 64)
		if err != nil || v < low || v > high {
			errs = append(errs, fmt.Errorf("KATALAB_RUNNER_%s must be a number from %g to %g", name, low, high))
		}
		return v
	}
	seconds := func(name string, def float64) time.Duration {
		return time.Duration(number(name, def, 1, 120) * float64(time.Second))
	}
	r := Runner{
		Addr: text("ADDR", ":8821"), Token: text("TOKEN", ""), Name: text("NAME", "runner"),
		DockerHost: text("DOCKER_HOST", "unix:///run/sandbox/docker.sock"),
		Capacity:   int(number("CAPACITY", 8, 1, 256)),
		MemoryMB:   int(number("MEMORY_MB", 512, 128, 8192)),
		DiskMB:     int(number("DISK_MB", 64, 16, 4096)),
		OutputKB:   int(number("OUTPUT_KB", 64, 1, 1024)),
		Processes:  int(number("PROCESSES", 128, 32, 4096)),
		CPUs:       number("CPUS", 1, 0.1, 16),
		BuildTime:  seconds("BUILD_SECONDS", 20), RunTime: seconds("RUN_SECONDS", 10),
	}
	if err := checkToken(r.Token); err != nil {
		errs = append(errs, err)
	}
	return r, errors.Join(errs...)
}

func checkToken(token string) error {
	if len(token) < 32 {
		return errors.New("KATALAB_RUNNER_TOKEN must have at least 32 characters; runner and backend share it")
	}
	return nil
}
