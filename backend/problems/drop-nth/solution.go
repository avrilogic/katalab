//go:build ignore

package main

// ListNode is the list as KataLab hands it to you. Do not change it.
type ListNode struct {
	Val  int
	Next *ListNode
}

func dropFromEnd(head *ListNode, n int) *ListNode {
	dummy := &ListNode{Next: head}
	lead, slow := dummy, dummy
	for i := 0; i < n; i++ {
		lead = lead.Next
	}
	for lead.Next != nil {
		lead, slow = lead.Next, slow.Next
	}
	slow.Next = slow.Next.Next
	return dummy.Next
}
