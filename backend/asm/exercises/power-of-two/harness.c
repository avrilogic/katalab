#include <stdio.h>

long power_of_two(unsigned long x);

int main(void) {
	{
		long got = (long)power_of_two(1UL);
		printf("power_of_two(%lu) = %ld", 1UL, got);
		if (got != (long)(1L)) {
			printf(", expected %ld\n", (long)(1L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)power_of_two(64UL);
		printf("power_of_two(%lu) = %ld", 64UL, got);
		if (got != (long)(1L)) {
			printf(", expected %ld\n", (long)(1L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)power_of_two(0UL);
		printf("power_of_two(%lu) = %ld", 0UL, got);
		if (got != (long)(0L)) {
			printf(", expected %ld\n", (long)(0L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)power_of_two(6UL);
		printf("power_of_two(%lu) = %ld", 6UL, got);
		if (got != (long)(0L)) {
			printf(", expected %ld\n", (long)(0L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)power_of_two(9223372036854775808UL);
		printf("power_of_two(%lu) = %ld", 9223372036854775808UL, got);
		if (got != (long)(1L)) {
			printf(", expected %ld\n", (long)(1L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)power_of_two(18446744073709551615UL);
		printf("power_of_two(%lu) = %ld", 18446744073709551615UL, got);
		if (got != (long)(0L)) {
			printf(", expected %ld\n", (long)(0L));
			return 1;
		}
		puts("");
	}
	return 0;
}
