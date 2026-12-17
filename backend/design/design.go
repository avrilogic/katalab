// Package design holds the system design course (spec 010): its parts,
// lessons with their checks, and design tasks. Every text, number and task is
// written for KataLab.
package design

import (
	"embed"
	"encoding/json"
	"fmt"
	"io/fs"
	"path"
	"sync"
)

//go:embed course.json lessons tasks
var files embed.FS

// Course is course.json: the course and its parts in order.
type Course struct {
	ID, Name, Description string
	Parts                 []Part
}

// Part is a group of entries; an entry is the id of a lesson or a task.
type Part struct {
	ID, Name, Intro string
	Entries         []string
}

// Option of a choice.
type Option struct{ Text, Why string }

// Check after a lesson; see course.Check.
type Check struct {
	ID, Kind, Question string
	Options            []Option
	Correct            int
	Items              []string
	Value, Factor      float64
	Unit, Worked, Why  string
}

// Lesson is lessons/<id>.json, and its further text from lessons/<id>.md.
type Lesson struct {
	ID                             string `json:"-"`
	Title, Question, Summary, Rule string
	Concepts                       []string
	Checks                         []Check
	// More is Markdown below the model; may be empty.
	More string `json:"-"`
}

// Task is tasks/<id>.json: a design task with its rubric and one possible
// design.
type Task struct {
	ID                        string `json:"-"`
	Title, Summary, Product   string
	Functional, NonFunctional []string
	// Prompts say per step what this task wants in it.
	Prompts  map[string]string
	Limits   struct{ Boxes, Arrows int }
	Concepts []string
	Rubric   []Point
	// Example is one possible design, in the form of a work's text.
	Example json.RawMessage
}

// Point of a rubric; Lesson is the id of a lesson of this course.
type Point struct {
	ID, Text string
	Must     bool
	Lesson   string
}

// Load returns the course and its lessons by id.
func Load() (Course, map[string]Lesson) {
	c := load()
	return c.course, c.lessons
}

// Tasks returns the design tasks by id.
func Tasks() map[string]Task { return load().tasks }

type all struct {
	course  Course
	lessons map[string]Lesson
	tasks   map[string]Task
}

var load = sync.OnceValue(func() all {
	var c Course
	if err := json.Unmarshal(read("course.json"), &c); err != nil {
		panic(fmt.Errorf("course.json: %w", err))
	}
	lessons, tasks := map[string]Lesson{}, map[string]Task{}
	for _, p := range c.Parts {
		for _, id := range p.Entries {
			if exists(path.Join("tasks", id+".json")) {
				var t Task
				if err := json.Unmarshal(read("tasks", id+".json"), &t); err != nil {
					panic(fmt.Errorf("tasks/%s.json: %w", id, err))
				}
				t.ID = id
				tasks[id] = t
				continue
			}
			if !exists(path.Join("lessons", id+".json")) {
				continue
			}
			var l Lesson
			if err := json.Unmarshal(read("lessons", id+".json"), &l); err != nil {
				panic(fmt.Errorf("lessons/%s.json: %w", id, err))
			}
			l.ID = id
			if exists(path.Join("lessons", id+".md")) {
				l.More = string(read("lessons", id+".md"))
			}
			lessons[id] = l
		}
	}
	return all{c, lessons, tasks}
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
