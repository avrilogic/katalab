#include <stdint.h>
#include <stdio.h>

int main(void) {
    uint8_t a = 200, b = 100;
    uint8_t sum = a + b;
    printf("%d, kept: %d\n", a + b, sum);
}
