#include <stdio.h>

long factorial(long n);

int main(void) {
	{
		long got = (long)factorial(0L);
		printf("factorial(%ld) = %ld", 0L, got);
		if (got != (long)(1L)) {
			printf(", expected %ld\n", (long)(1L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)factorial(1L);
		printf("factorial(%ld) = %ld", 1L, got);
		if (got != (long)(1L)) {
			printf(", expected %ld\n", (long)(1L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)factorial(5L);
		printf("factorial(%ld) = %ld", 5L, got);
		if (got != (long)(120L)) {
			printf(", expected %ld\n", (long)(120L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)factorial(10L);
		printf("factorial(%ld) = %ld", 10L, got);
		if (got != (long)(3628800L)) {
			printf(", expected %ld\n", (long)(3628800L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)factorial(20L);
		printf("factorial(%ld) = %ld", 20L, got);
		if (got != (long)(2432902008176640000L)) {
			printf(", expected %ld\n", (long)(2432902008176640000L));
			return 1;
		}
		puts("");
	}
	return 0;
}
