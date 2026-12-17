#include <string>
#include <vector>

// The list as KataLab hands it to you. Do not change it.
struct ListNode {
	long long val;
	ListNode *next;
};

ListNode *alternate_ends(ListNode *head) {
	if (head == nullptr) {
		return nullptr;
	}
	ListNode *slow = head, *fast = head;
	while (fast->next != nullptr && fast->next->next != nullptr) {
		slow = slow->next;
		fast = fast->next->next;
	}
	ListNode *back = slow->next, *prev = nullptr;
	slow->next = nullptr;
	while (back != nullptr) {
		ListNode *next = back->next;
		back->next = prev;
		prev = back;
		back = next;
	}
	for (ListNode *front = head, *rest = prev; rest != nullptr;) {
		ListNode *front_next = front->next, *rest_next = rest->next;
		front->next = rest;
		rest->next = front_next;
		front = front_next;
		rest = rest_next;
	}
	return head;
}
