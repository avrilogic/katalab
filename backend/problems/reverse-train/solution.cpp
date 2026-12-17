#include <string>
#include <vector>

// The list as KataLab hands it to you. Do not change it.
struct ListNode {
	long long val;
	ListNode *next;
};

ListNode *reverse_train(ListNode *head) {
	ListNode *prev = nullptr;
	while (head != nullptr) {
		ListNode *next = head->next;
		head->next = prev;
		prev = head;
		head = next;
	}
	return prev;
}
