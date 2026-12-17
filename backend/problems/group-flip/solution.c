#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

/* The list as KataLab hands it to you. Do not change it. */
struct ListNode {
	int64_t val;
	struct ListNode *next;
};

struct ListNode *flip_groups(struct ListNode *head, int64_t k) {
	struct ListNode dummy = {0, head};
	struct ListNode *tail = &dummy;
	for (;;) {
		struct ListNode *probe = tail->next;
		for (int64_t i = 0; i < k; i++) {
			if (probe == NULL) {
				return dummy.next;
			}
			probe = probe->next;
		}
		struct ListNode *first = tail->next, *cur = first, *prev = probe;
		for (int64_t i = 0; i < k; i++) {
			struct ListNode *next = cur->next;
			cur->next = prev;
			prev = cur;
			cur = next;
		}
		tail->next = prev;
		tail = first;
	}
}
