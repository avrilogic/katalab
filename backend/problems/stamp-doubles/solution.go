//go:build ignore

package main

// ListNode is the list as KataLab hands it to you. Do not change it.
type ListNode struct {
	Val  int
	Next *ListNode
}

func dropDoubles(head *ListNode) *ListNode {
	for node := head; node != nil; node = node.Next {
		for node.Next != nil && node.Next.Val == node.Val {
			node.Next = node.Next.Next
		}
	}
	return head
}
