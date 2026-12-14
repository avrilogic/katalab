#include <stdint.h>

volatile uint16_t ticks;

uint16_t now(void) {
    __asm__ volatile("cli");
    uint16_t copy = ticks;
    __asm__ volatile("sei");
    return copy;
}
