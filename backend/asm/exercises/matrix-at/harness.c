#include <stdio.h>

long at(const long *m, long cols, long row, long col);

int main(void) {
	{
		long got = (long)at((long[]){1, 2, 3, 4, 5, 6}, 3L, 1L, 2L);
		printf("at({{1, 2, 3}, {4, 5, 6}}, 3, 1, 2) = %ld", got);
		if (got != (long)(6L)) {
			printf(", expected %ld\n", (long)(6L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)at((long[]){1, 2, 3, 4, 5, 6}, 3L, 0L, 0L);
		printf("at({{1, 2, 3}, {4, 5, 6}}, 3, 0, 0) = %ld", got);
		if (got != (long)(1L)) {
			printf(", expected %ld\n", (long)(1L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)at((long[]){1, 2, 3, 4, 5, 6}, 2L, 2L, 1L);
		printf("at({{1, 2}, {3, 4}, {5, 6}}, 2, 2, 1) = %ld", got);
		if (got != (long)(6L)) {
			printf(", expected %ld\n", (long)(6L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)at((long[]){1, 2, 3, 4, 5, 6}, 2L, 1L, 0L);
		printf("at({{1, 2}, {3, 4}, {5, 6}}, 2, 1, 0) = %ld", got);
		if (got != (long)(3L)) {
			printf(", expected %ld\n", (long)(3L));
			return 1;
		}
		puts("");
	}
	return 0;
}
