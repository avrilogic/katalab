#include <stdio.h>
#include <stdlib.h>

int *squares(int n) {
    int *list = malloc(n * sizeof *list);
    for (int i = 0; i < n; i++)
        list[i] = i * i;
    return list;
}

int main(void) {
    int *mine = squares(3);
    free(mine);
    printf("%d\n", mine[2]);
}
