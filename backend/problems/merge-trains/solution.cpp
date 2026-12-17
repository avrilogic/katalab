#include <string>
#include <vector>

// The list as KataLab hands it to you. Do not change it.
struct ListNode {
	long long val;
	ListNode *next;
};

ListNode *merge_queues(ListNode *first, ListNode *second) {
	ListNode head{0, nullptr};
	ListNode *tail = &head;
	while (first != nullptr && second != nullptr) {
		if (first->val <= second->val) {
			tail->next = first;
			first = first->next;
		} else {
			tail->next = second;
			second = second->next;
		}
		tail = tail->next;
	}
	tail->next = first != nullptr ? first : second;
	return head.next;
}
