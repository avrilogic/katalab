#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

/* The list as KataLab hands it to you. Do not change it. */
struct ListNode {
	int64_t val;
	struct ListNode *next;
};

struct ListNode *merge_queues(struct ListNode *first, struct ListNode *second) {
	struct ListNode head = {0, NULL};
	struct ListNode *tail = &head;
	while (first != NULL && second != NULL) {
		if (first->val <= second->val) {
			tail->next = first;
			first = first->next;
		} else {
			tail->next = second;
			second = second->next;
		}
		tail = tail->next;
	}
	tail->next = first != NULL ? first : second;
	return head.next;
}
