#include <stdint.h>

volatile uint16_t ticks;

uint16_t now(void) {
    return ticks;
}
