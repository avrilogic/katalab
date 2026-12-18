// Package asm holds the assembly course (spec 011): x86-64 in Intel syntax,
// lessons of exercises, each with its task, hint, starter, model solution
// and, for a function, the C harness that calls it. Every text and test is
// written for KataLab.
package asm

import (
	"embed"
	"encoding/json"
	"fmt"
	"io/fs"
	"path"
	"strconv"
	"sync"
)

//go:embed course.json lessons exercises
var files embed.FS

// Course is course.json: the course and its lessons in order.
type Course struct {
	ID, Name, Description string
	Lessons               []Lesson
}

// Lesson is a group of exercises, with an introduction in lessons/<id>.md.
type Lesson struct {
	ID, Name  string
	Exercises []string
	Intro     string `json:"-"`
}

// Exercise is exercises/<id>/: exercise.json and the files beside it.
type Exercise struct {
	ID          string `json:"-"`
	Title       string
	Description string
	// Concepts, the main one first (spec 008).
	Concepts []string
	// Exit and Output are what a program must end with and print; nil and
	// empty when the harness decides.
	Exit   *int
	Output string
	// Task and Hint are Markdown.
	Task, Hint        string `json:"-"`
	Starter, Solution string `json:"-"`
	// Harness is the C program that calls a function; empty for a program
	// of its own.
	Harness string `json:"-"`
}

// Files are what the runner gets beside the source: the harness and what
// asmrun compares.
func (e Exercise) Files() map[string]string {
	f := map[string]string{}
	if e.Harness != "" {
		f["harness.c"] = e.Harness
	}
	if e.Exit != nil {
		f["expected_exit.txt"] = strconv.Itoa(*e.Exit)
	}
	if e.Output != "" {
		f["expected_output.txt"] = e.Output
	}
	return f
}

// Load returns the course and its exercises by id.
var Load = sync.OnceValues(func() (Course, map[string]Exercise) {
	var c Course
	if err := json.Unmarshal(read("course.json"), &c); err != nil {
		panic(fmt.Errorf("course.json: %w", err))
	}
	all := map[string]Exercise{}
	for i, l := range c.Lessons {
		c.Lessons[i].Intro = string(read("lessons", l.ID+".md"))
		for _, id := range l.Exercises {
			var e Exercise
			if err := json.Unmarshal(read("exercises", id, "exercise.json"), &e); err != nil {
				panic(fmt.Errorf("exercises/%s/exercise.json: %w", id, err))
			}
			e.ID = id
			e.Task = string(read("exercises", id, "task.md"))
			e.Hint = string(read("exercises", id, "hint.md"))
			e.Starter = string(read("exercises", id, "starter.s"))
			e.Solution = string(read("exercises", id, "solution.s"))
			if exists(path.Join("exercises", id, "harness.c")) {
				e.Harness = string(read("exercises", id, "harness.c"))
			}
			all[id] = e
		}
	}
	return c, all
})

func read(name ...string) []byte {
	b, err := files.ReadFile(path.Join(name...))
	if err != nil {
		panic(err) // part of the program
	}
	return b
}

func exists(name string) bool {
	_, err := fs.Stat(files, name)
	return err == nil
}
