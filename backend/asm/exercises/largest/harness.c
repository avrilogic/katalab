#include <stdio.h>

long largest(const long *numbers, long count);

int main(void) {
	{
		long got = (long)largest((long[]){3, 9, 2}, 3L);
		printf("largest({3, 9, 2}, 3) = %ld", got);
		if (got != (long)(9L)) {
			printf(", expected %ld\n", (long)(9L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)largest((long[]){-5, -2, -9}, 3L);
		printf("largest({-5, -2, -9}, 3) = %ld", got);
		if (got != (long)(-2L)) {
			printf(", expected %ld\n", (long)(-2L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)largest((long[]){7}, 1L);
		printf("largest({7}, 1) = %ld", got);
		if (got != (long)(7L)) {
			printf(", expected %ld\n", (long)(7L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)largest((long[]){1, 2, 3, 4, 5, 6, 7, 100}, 8L);
		printf("largest({1, ..., 7, 100}, 8) = %ld", got);
		if (got != (long)(100L)) {
			printf(", expected %ld\n", (long)(100L));
			return 1;
		}
		puts("");
	}
	return 0;
}
