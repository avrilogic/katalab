#include <string>
#include <vector>

// The list as KataLab hands it to you. Do not change it.
struct ListNode {
	long long val;
	ListNode *next;
};

ListNode *flip_groups(ListNode *head, long long k) {
	ListNode dummy{0, head};
	ListNode *tail = &dummy;
	for (;;) {
		ListNode *probe = tail->next;
		for (long long i = 0; i < k; i++) {
			if (probe == nullptr) {
				return dummy.next;
			}
			probe = probe->next;
		}
		ListNode *first = tail->next, *cur = first, *prev = probe;
		for (long long i = 0; i < k; i++) {
			ListNode *next = cur->next;
			cur->next = prev;
			prev = cur;
			cur = next;
		}
		tail->next = prev;
		tail = first;
	}
}
