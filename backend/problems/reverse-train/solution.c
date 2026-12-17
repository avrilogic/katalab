#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

/* The list as KataLab hands it to you. Do not change it. */
struct ListNode {
	int64_t val;
	struct ListNode *next;
};

struct ListNode *reverse_train(struct ListNode *head) {
	struct ListNode *prev = NULL;
	while (head != NULL) {
		struct ListNode *next = head->next;
		head->next = prev;
		prev = head;
		head = next;
	}
	return prev;
}
