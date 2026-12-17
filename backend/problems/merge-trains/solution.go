//go:build ignore

package main

// ListNode is the list as KataLab hands it to you. Do not change it.
type ListNode struct {
	Val  int
	Next *ListNode
}

func mergeQueues(first *ListNode, second *ListNode) *ListNode {
	head := &ListNode{}
	tail := head
	for first != nil && second != nil {
		if first.Val <= second.Val {
			tail.Next, first = first, first.Next
		} else {
			tail.Next, second = second, second.Next
		}
		tail = tail.Next
	}
	if first != nil {
		tail.Next = first
	} else {
		tail.Next = second
	}
	return head.Next
}
