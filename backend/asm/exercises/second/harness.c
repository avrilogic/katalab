#include <stdio.h>
#include <stdlib.h>

long second(const long *numbers);

int main(void) {
	{
		long got = (long)second((long[]){1, 2, 3});
		printf("second({1, 2, 3}) = %ld", got);
		if (got != (long)(2L)) {
			printf(", expected %ld\n", (long)(2L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)second((long[]){-5, -6});
		printf("second({-5, -6}) = %ld", got);
		if (got != (long)(-6L)) {
			printf(", expected %ld\n", (long)(-6L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)second((long[]){0, 123456789012L, 0});
		printf("second({0, 123456789012, 0}) = %ld", got);
		if (got != (long)(123456789012L)) {
			printf(", expected %ld\n", (long)(123456789012L));
			return 1;
		}
		puts("");
	}
	return 0;
}
