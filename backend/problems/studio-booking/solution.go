//go:build ignore

package main

func addBooking(blocks [][]int, booking []int) [][]int {
	start, end := booking[0], booking[1]
	out := make([][]int, 0, len(blocks)+1)
	i := 0
	for ; i < len(blocks) && blocks[i][1] < start; i++ {
		out = append(out, blocks[i])
	}
	for ; i < len(blocks) && blocks[i][0] <= end; i++ {
		start = min(start, blocks[i][0])
		end = max(end, blocks[i][1])
	}
	out = append(out, []int{start, end})
	return append(out, blocks[i:]...)
}
