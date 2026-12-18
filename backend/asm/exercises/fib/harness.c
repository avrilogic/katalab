#include <stdio.h>

long fib(long n);

int main(void) {
	{
		long got = (long)fib(0L);
		printf("fib(%ld) = %ld", 0L, got);
		if (got != (long)(0L)) {
			printf(", expected %ld\n", (long)(0L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)fib(1L);
		printf("fib(%ld) = %ld", 1L, got);
		if (got != (long)(1L)) {
			printf(", expected %ld\n", (long)(1L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)fib(2L);
		printf("fib(%ld) = %ld", 2L, got);
		if (got != (long)(1L)) {
			printf(", expected %ld\n", (long)(1L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)fib(10L);
		printf("fib(%ld) = %ld", 10L, got);
		if (got != (long)(55L)) {
			printf(", expected %ld\n", (long)(55L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)fib(90L);
		printf("fib(%ld) = %ld", 90L, got);
		if (got != (long)(2880067194370816120L)) {
			printf(", expected %ld\n", (long)(2880067194370816120L));
			return 1;
		}
		puts("");
	}
	return 0;
}
