package main

import (
	"fmt"
	"math"
	"unsafe"
)

// name, size, alignment, smallest, biggest
func show[T any](name string, min, max any) {
	var x T
	fmt.Printf("%s|%d|%d|%v|%v\n", name, unsafe.Sizeof(x), unsafe.Alignof(x), min, max)
}

func main() {
	show[int8]("int8", math.MinInt8, math.MaxInt8)
	show[uint8]("uint8", 0, math.MaxUint8)
	show[int16]("int16", math.MinInt16, math.MaxInt16)
	show[uint16]("uint16", 0, math.MaxUint16)
	show[int32]("int32", math.MinInt32, math.MaxInt32)
	show[uint32]("uint32", 0, math.MaxUint32)
	show[int64]("int64", math.MinInt64, math.MaxInt64)
	show[uint64]("uint64", 0, uint64(math.MaxUint64))
	show[int]("int", math.MinInt, math.MaxInt)
	show[uint]("uint", 0, uint(math.MaxUint))
	show[uintptr]("uintptr", "", "")
	show[float32]("float32", "", math.MaxFloat32)
	show[float64]("float64", "", math.MaxFloat64)
	show[complex64]("complex64", "", "")
	show[complex128]("complex128", "", "")
	show[bool]("bool", "", "")
	show[byte]("byte", 0, math.MaxUint8)
	show[rune]("rune", math.MinInt32, math.MaxInt32)
	show[string]("string", "", "")
	show[*int32]("*int32", "", "")
	show[unsafe.Pointer]("unsafe.Pointer", "", "")
	show[[4]int32]("[4]int32", "", "")
	show[[]int32]("[]int32", "", "")
	show[map[string]int]("map[string]int", "", "")
	show[chan int]("chan int", "", "")
	show[func()]("func()", "", "")
	show[any]("any", "", "")
	show[struct{}]("struct{}", "", "")
}
