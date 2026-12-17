#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

/* The list as KataLab hands it to you. Do not change it. */
struct ListNode {
	int64_t val;
	struct ListNode *next;
};

struct ListNode *drop_doubles(struct ListNode *head) {
	for (struct ListNode *node = head; node != NULL; node = node->next) {
		while (node->next != NULL && node->next->val == node->val) {
			struct ListNode *twin = node->next;
			node->next = twin->next;
			free(twin);
		}
	}
	return head;
}
