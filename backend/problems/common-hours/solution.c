#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t shared_minutes(size_t first_rows, size_t first_cols, int64_t first[first_rows][first_cols], size_t second_rows,
					   size_t second_cols, int64_t second[second_rows][second_cols]) {
	size_t i = 0, j = 0;
	int64_t total = 0;
	while (i < first_rows && j < second_rows) {
		int64_t start = first[i][0] > second[j][0] ? first[i][0] : second[j][0];
		int64_t end = first[i][1] < second[j][1] ? first[i][1] : second[j][1];
		if (start < end) {
			total += end - start;
		}
		if (first[i][1] < second[j][1]) {
			i++;
		} else {
			j++;
		}
	}
	return total;
}
