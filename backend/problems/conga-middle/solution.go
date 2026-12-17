//go:build ignore

package main

// ListNode is the list as KataLab hands it to you. Do not change it.
type ListNode struct {
	Val  int
	Next *ListNode
}

func fromMiddle(head *ListNode) *ListNode {
	slow, fast := head, head
	for fast != nil && fast.Next != nil {
		slow, fast = slow.Next, fast.Next.Next
	}
	return slow
}
