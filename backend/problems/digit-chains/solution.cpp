#include <string>
#include <vector>

// The list as KataLab hands it to you. Do not change it.
struct ListNode {
	long long val;
	ListNode *next;
};

ListNode *add_counters(ListNode *first, ListNode *second) {
	ListNode dummy{0, nullptr};
	ListNode *tail = &dummy;
	long long carry = 0;
	while (first != nullptr || second != nullptr || carry > 0) {
		long long total = carry;
		if (first != nullptr) {
			total += first->val;
			first = first->next;
		}
		if (second != nullptr) {
			total += second->val;
			second = second->next;
		}
		tail->next = new ListNode{total % 10, nullptr};
		tail = tail->next;
		carry = total / 10;
	}
	return dummy.next;
}
