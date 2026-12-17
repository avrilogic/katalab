#include <string>
#include <vector>

// The list as KataLab hands it to you. Do not change it.
struct ListNode {
	long long val;
	ListNode *next;
};

ListNode *drop_from_end(ListNode *head, long long n) {
	ListNode dummy{0, head};
	ListNode *lead = &dummy, *slow = &dummy;
	for (long long i = 0; i < n; i++) {
		lead = lead->next;
	}
	while (lead->next != nullptr) {
		lead = lead->next;
		slow = slow->next;
	}
	slow->next = slow->next->next;
	return dummy.next;
}
