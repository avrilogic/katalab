#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

/* The list as KataLab hands it to you. Do not change it. */
struct ListNode {
	int64_t val;
	struct ListNode *next;
};

struct ListNode *alternate_ends(struct ListNode *head) {
	if (head == NULL) {
		return NULL;
	}
	struct ListNode *slow = head, *fast = head;
	while (fast->next != NULL && fast->next->next != NULL) {
		slow = slow->next;
		fast = fast->next->next;
	}
	struct ListNode *back = slow->next, *prev = NULL;
	slow->next = NULL;
	while (back != NULL) {
		struct ListNode *next = back->next;
		back->next = prev;
		prev = back;
		back = next;
	}
	struct ListNode *front = head;
	back = prev;
	while (back != NULL) {
		struct ListNode *front_next = front->next, *back_next = back->next;
		front->next = back;
		back->next = front_next;
		front = front_next;
		back = back_next;
	}
	return head;
}
