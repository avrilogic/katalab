#include <stdint.h>

#define PORTB (*(volatile uint8_t *)0x25)

void blink(void) {
    PORTB = 1;
    PORTB = 0;
    PORTB = 1;
}
