#include <float.h>
#include <limits.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <wchar.h>

// name, size, alignment, smallest, biggest
#define TYPE(T) printf("%s|%zu|%zu||\n", #T, sizeof(T), _Alignof(T))
#define SIGNED(T, MIN, MAX) printf("%s|%zu|%zu|%lld|%lld\n", #T, sizeof(T), _Alignof(T), (long long)MIN, (long long)MAX)
#define UNSIGNED(T, MAX) printf("%s|%zu|%zu|0|%llu\n", #T, sizeof(T), _Alignof(T), (unsigned long long)MAX)
#define REAL(T, MAX) printf("%s|%zu|%zu||%Lg\n", #T, sizeof(T), _Alignof(T), (long double)MAX)

typedef void (*function)(void);

int main(void) {
    SIGNED(signed char, SCHAR_MIN, SCHAR_MAX);
    UNSIGNED(unsigned char, UCHAR_MAX);
    SIGNED(short, SHRT_MIN, SHRT_MAX);
    UNSIGNED(unsigned short, USHRT_MAX);
    SIGNED(int, INT_MIN, INT_MAX);
    UNSIGNED(unsigned int, UINT_MAX);
    SIGNED(long, LONG_MIN, LONG_MAX);
    UNSIGNED(unsigned long, ULONG_MAX);
    SIGNED(long long, LLONG_MIN, LLONG_MAX);
    UNSIGNED(unsigned long long, ULLONG_MAX);
    SIGNED(int8_t, INT8_MIN, INT8_MAX);
    UNSIGNED(uint8_t, UINT8_MAX);
    SIGNED(int16_t, INT16_MIN, INT16_MAX);
    UNSIGNED(uint16_t, UINT16_MAX);
    SIGNED(int32_t, INT32_MIN, INT32_MAX);
    UNSIGNED(uint32_t, UINT32_MAX);
    SIGNED(int64_t, INT64_MIN, INT64_MAX);
    UNSIGNED(uint64_t, UINT64_MAX);
    TYPE(__int128);
    UNSIGNED(size_t, SIZE_MAX);
    SIGNED(ptrdiff_t, PTRDIFF_MIN, PTRDIFF_MAX);
    UNSIGNED(uintptr_t, UINTPTR_MAX);
    REAL(float, FLT_MAX);
    REAL(double, DBL_MAX);
    REAL(long double, LDBL_MAX);
    TYPE(double _Complex);
    UNSIGNED(bool, true);
    SIGNED(char, CHAR_MIN, CHAR_MAX);
    SIGNED(wchar_t, WCHAR_MIN, WCHAR_MAX);
    TYPE(void *);
    TYPE(char *);
    TYPE(function);
}
