#include <string>
#include <vector>

// The list as KataLab hands it to you. Do not change it.
struct ListNode {
	long long val;
	ListNode *next;
};

ListNode *drop_doubles(ListNode *head) {
	for (ListNode *node = head; node != nullptr; node = node->next) {
		while (node->next != nullptr && node->next->val == node->val) {
			ListNode *twin = node->next;
			node->next = twin->next;
			delete twin;
		}
	}
	return head;
}
