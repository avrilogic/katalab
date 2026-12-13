// Package exercises holds the exercises' files; README.md says where they
// come from.
package exercises

import "embed"

// Files holds index.json and what it names, with the solutions.
//
//go:embed index.json rustlings clings
var Files embed.FS
