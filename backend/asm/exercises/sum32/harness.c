#include <stdio.h>

long sum32(const int *numbers, long count);

int main(void) {
	{
		long got = (long)sum32((int[]){1, 2, 3}, 3L);
		printf("sum32({1, 2, 3}, 3) = %ld", got);
		if (got != (long)(6L)) {
			printf(", expected %ld\n", (long)(6L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)sum32((int[]){-1, -1}, 2L);
		printf("sum32({-1, -1}, 2) = %ld", got);
		if (got != (long)(-2L)) {
			printf(", expected %ld\n", (long)(-2L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)sum32((int[]){2147483647, 2147483647}, 2L);
		printf("sum32({2147483647, 2147483647}, 2) = %ld", got);
		if (got != (long)(4294967294L)) {
			printf(", expected %ld\n", (long)(4294967294L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)sum32((int[]){5}, 0L);
		printf("sum32({5}, 0) = %ld", got);
		if (got != (long)(0L)) {
			printf(", expected %ld\n", (long)(0L));
			return 1;
		}
		puts("");
	}
	return 0;
}
