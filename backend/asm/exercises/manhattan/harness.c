#include <stdio.h>

struct point {
	long x;
	long y;
};

long manhattan(const struct point *p);

int main(void) {
	{
		long got = (long)manhattan(&(struct point){3, 4});
		printf("manhattan({3, 4}) = %ld", got);
		if (got != (long)(7L)) {
			printf(", expected %ld\n", (long)(7L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)manhattan(&(struct point){-3, 4});
		printf("manhattan({-3, 4}) = %ld", got);
		if (got != (long)(7L)) {
			printf(", expected %ld\n", (long)(7L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)manhattan(&(struct point){-5, -6});
		printf("manhattan({-5, -6}) = %ld", got);
		if (got != (long)(11L)) {
			printf(", expected %ld\n", (long)(11L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)manhattan(&(struct point){0, 0});
		printf("manhattan({0, 0}) = %ld", got);
		if (got != (long)(0L)) {
			printf(", expected %ld\n", (long)(0L));
			return 1;
		}
		puts("");
	}
	return 0;
}
