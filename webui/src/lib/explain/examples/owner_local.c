#include <stdio.h>

int *squares(int n) {
    int list[n];
    for (int i = 0; i < n; i++)
        list[i] = i * i;
    return list;
}

int main(void) {
    int *mine = squares(3);
    printf("%d\n", mine[2]);
}
