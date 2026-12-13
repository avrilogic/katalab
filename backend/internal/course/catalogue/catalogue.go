// Package catalogue reads the courses that are built into the binary.
package catalogue

import (
	"katalab/exercises"
	"katalab/internal/course"
)

// Catalogue implements course.Catalogue.
type Catalogue struct {
	courses []course.Course
	byID    map[string]course.Exercise
}

var _ course.Catalogue = Catalogue{}

// Courses implements course.Catalogue.
func (c Catalogue) Courses() []course.Course { return c.courses }

// Exercise implements course.Catalogue.
func (c Catalogue) Exercise(id string) (course.Exercise, bool) {
	e, ok := c.byID[id]
	return e, ok
}

// Embedded returns the built-in courses.
func Embedded() Catalogue {
	c := Catalogue{byID: map[string]course.Exercise{}}
	for _, from := range exercises.Load() {
		to := course.Course{
			ID: from.ID, Name: from.Name, Description: from.Description, Language: from.Language,
			Origin: from.Origin, License: from.License, Credits: from.Credits,
		}
		for _, l := range from.Lessons {
			lesson := course.Lesson{ID: l.ID, Name: l.Name, Intro: l.Intro}
			for _, e := range l.Exercises {
				ex := course.Exercise{
					ID: e.ID, Name: e.Name, Language: e.Language, Description: e.Description, Hint: e.Hint,
					Intro: l.Intro, Source: e.Source, Solution: e.Solution,
				}
				lesson.Exercises = append(lesson.Exercises, ex)
				c.byID[e.ID] = ex
			}
			to.Lessons = append(to.Lessons, lesson)
		}
		c.courses = append(c.courses, to)
	}
	return c
}
