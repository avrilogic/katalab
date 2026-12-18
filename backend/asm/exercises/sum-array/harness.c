#include <stdio.h>
#include <stdlib.h>

long sum(const long *numbers, long count);

int main(void) {
	{
		long got = (long)sum((long[]){1, 2, 3}, 3L);
		printf("sum({1, 2, 3}, 3) = %ld", got);
		if (got != (long)(6L)) {
			printf(", expected %ld\n", (long)(6L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)sum((long[]){5}, 0L);
		printf("sum({5}, 0) = %ld", got);
		if (got != (long)(0L)) {
			printf(", expected %ld\n", (long)(0L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)sum((long[]){-4, 10, -6, 7}, 4L);
		printf("sum({-4, 10, -6, 7}, 4) = %ld", got);
		if (got != (long)(7L)) {
			printf(", expected %ld\n", (long)(7L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)sum((long[]){4000000000L, 4000000000L}, 2L);
		printf("sum({4000000000, 4000000000}, 2) = %ld", got);
		if (got != (long)(8000000000L)) {
			printf(", expected %ld\n", (long)(8000000000L));
			return 1;
		}
		puts("");
	}
	return 0;
}
