#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

/* The list as KataLab hands it to you. Do not change it. */
struct ListNode {
	int64_t val;
	struct ListNode *next;
};

struct ListNode *add_counters(struct ListNode *first, struct ListNode *second) {
	struct ListNode dummy = {0, NULL};
	struct ListNode *tail = &dummy;
	int64_t carry = 0;
	while (first != NULL || second != NULL || carry > 0) {
		int64_t total = carry;
		if (first != NULL) {
			total += first->val;
			first = first->next;
		}
		if (second != NULL) {
			total += second->val;
			second = second->next;
		}
		struct ListNode *digit = malloc(sizeof *digit);
		if (digit == NULL) {
			abort();
		}
		digit->val = total % 10;
		digit->next = NULL;
		tail->next = digit;
		tail = digit;
		carry = total / 10;
	}
	return dummy.next;
}
