//go:build ignore

package main

// ListNode is the list as KataLab hands it to you. Do not change it.
type ListNode struct {
	Val  int
	Next *ListNode
}

func addCounters(first *ListNode, second *ListNode) *ListNode {
	dummy := &ListNode{}
	tail, carry := dummy, 0
	for first != nil || second != nil || carry > 0 {
		total := carry
		if first != nil {
			total += first.Val
			first = first.Next
		}
		if second != nil {
			total += second.Val
			second = second.Next
		}
		tail.Next = &ListNode{Val: total % 10}
		tail = tail.Next
		carry = total / 10
	}
	return dummy.Next
}
