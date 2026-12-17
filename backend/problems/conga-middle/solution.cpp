#include <string>
#include <vector>

// The list as KataLab hands it to you. Do not change it.
struct ListNode {
	long long val;
	ListNode *next;
};

ListNode *from_middle(ListNode *head) {
	ListNode *slow = head, *fast = head;
	while (fast != nullptr && fast->next != nullptr) {
		slow = slow->next;
		fast = fast->next->next;
	}
	return slow;
}
