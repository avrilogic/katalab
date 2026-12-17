//go:build ignore

package main

// ListNode is the list as KataLab hands it to you. Do not change it.
type ListNode struct {
	Val  int
	Next *ListNode
}

func flipGroups(head *ListNode, k int) *ListNode {
	dummy := &ListNode{Next: head}
	tail := dummy
	for {
		probe := tail.Next
		for i := 0; i < k; i++ {
			if probe == nil {
				return dummy.Next
			}
			probe = probe.Next
		}
		first := tail.Next
		prev, cur := probe, first
		for i := 0; i < k; i++ {
			cur.Next, prev, cur = prev, cur, cur.Next
		}
		tail.Next = prev
		tail = first
	}
}
