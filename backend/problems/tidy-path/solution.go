//go:build ignore

package main

import "strings"

func tidyPath(path string) string {
	var folders []string
	for _, part := range strings.Split(path, "/") {
		switch part {
		case "", ".":
		case "..":
			if len(folders) > 0 {
				folders = folders[:len(folders)-1]
			}
		default:
			folders = append(folders, part)
		}
	}
	return "/" + strings.Join(folders, "/")
}
