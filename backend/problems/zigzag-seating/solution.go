//go:build ignore

package main

// ListNode is the list as KataLab hands it to you. Do not change it.
type ListNode struct {
	Val  int
	Next *ListNode
}

func alternateEnds(head *ListNode) *ListNode {
	if head == nil {
		return nil
	}
	slow, fast := head, head
	for fast.Next != nil && fast.Next.Next != nil {
		slow, fast = slow.Next, fast.Next.Next
	}
	back := slow.Next
	slow.Next = nil
	var prev *ListNode
	for back != nil {
		back.Next, prev, back = prev, back, back.Next
	}
	for front, back := head, prev; back != nil; {
		frontNext, backNext := front.Next, back.Next
		front.Next, back.Next = back, frontNext
		front, back = frontNext, backNext
	}
	return head
}
