#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

/* The list as KataLab hands it to you. Do not change it. */
struct ListNode {
	int64_t val;
	struct ListNode *next;
};

struct ListNode *drop_from_end(struct ListNode *head, int64_t n) {
	struct ListNode dummy = {0, head};
	struct ListNode *lead = &dummy, *slow = &dummy;
	for (int64_t i = 0; i < n; i++) {
		lead = lead->next;
	}
	while (lead->next != NULL) {
		lead = lead->next;
		slow = slow->next;
	}
	slow->next = slow->next->next;
	return dummy.next;
}
