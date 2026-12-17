# Tags for review

**Status**: reviewed by Jean on 2026-12-17: nothing to change.

Proposed by Claude on 2026-12-17 (FR-002). Jean or an admin checks them once;
a change goes into `backend/exercises/tags/<course>.json` (the first concept is the
main one) and this table is written again from those files. Explainers name
theirs in `backend/exercises/explainers.json`.

Mark a row with ✗ and a note where a tag is wrong; ✓ for the whole file when done.

## Concepts

| Area | Concept | Id | Exercises (main / side) |
|---|---|---|---|
| Language basics | Variables and mutability | `variables` | 9 / 5 |
| Language basics | Functions | `functions` | 10 / 3 |
| Language basics | Control flow | `control-flow` | 5 / 4 |
| Language basics | Numbers and their types | `numbers` | 8 / 5 |
| Language basics | Strings and text | `strings` | 14 / 5 |
| Language basics | Arrays and collections | `collections` | 14 / 5 |
| Language basics | Modules and visibility | `modules` | 3 / 1 |
| Language basics | Macros and the preprocessor | `macros` | 12 / 0 |
| Language basics | Input, output and files | `io` | 8 / 2 |
| Memory and ownership | Ownership and moves | `ownership` | 3 / 6 |
| Memory and ownership | Borrowing and references | `borrowing` | 2 / 7 |
| Memory and ownership | Lifetimes | `lifetimes` | 3 / 1 |
| Memory and ownership | Pointers and references | `pointers` | 9 / 13 |
| Memory and ownership | Heap memory | `heap` | 6 / 4 |
| Memory and ownership | Smart pointers | `smart-pointers` | 4 / 2 |
| Memory and ownership | Memory layout | `memory-layout` | 4 / 4 |
| Memory and ownership | Undefined behaviour | `undefined-behaviour` | 3 / 6 |
| Error handling | Error handling | `error-handling` | 8 / 6 |
| Error handling | Absent values | `option` | 3 / 2 |
| Error handling | Testing | `testing` | 6 / 0 |
| Concurrency | Threads and shared state | `threads` | 3 / 2 |
| Concurrency | Async code | `async` | 1 / 0 |
| Types and abstractions | Structs, enums and matching | `structs-enums` | 10 / 11 |
| Types and abstractions | Generics and traits | `generics-traits` | 8 / 2 |
| Types and abstractions | Iterators and closures | `iterators` | 5 / 1 |
| Types and abstractions | Conversions | `conversions` | 5 / 2 |
| Types and abstractions | Function pointers and callbacks | `function-pointers` | 4 / 1 |
| Low level and assembly | Bits and bytes | `bits` | 1 / 4 |
| Low level and assembly | Linking and storage | `linkage` | 4 / 0 |

Algorithms and system design have no concepts yet; they come with specs 009 and 010.

## Rustlings

| Lesson | Exercise | Main concept | Also | OK? |
|---|---|---|---|---|
| Intro | `intro1` | Input, output and files |  | |
| Intro | `intro2` | Input, output and files |  | |
| Variables | `variables1` | Variables and mutability |  | |
| Variables | `variables2` | Variables and mutability |  | |
| Variables | `variables3` | Variables and mutability |  | |
| Variables | `variables4` | Variables and mutability |  | |
| Variables | `variables5` | Variables and mutability |  | |
| Variables | `variables6` | Variables and mutability | Numbers and their types | |
| Functions | `functions1` | Functions |  | |
| Functions | `functions2` | Functions |  | |
| Functions | `functions3` | Functions |  | |
| Functions | `functions4` | Functions | Numbers and their types | |
| Functions | `functions5` | Functions |  | |
| If | `if1` | Control flow |  | |
| If | `if2` | Control flow | Strings and text | |
| If | `if3` | Control flow |  | |
| Quiz 1 | `quiz1` | Functions | Control flow, Variables and mutability | |
| Primitive types | `primitive_types1` | Numbers and their types | Control flow | |
| Primitive types | `primitive_types2` | Numbers and their types | Strings and text | |
| Primitive types | `primitive_types3` | Arrays and collections |  | |
| Primitive types | `primitive_types4` | Arrays and collections | Borrowing and references | |
| Primitive types | `primitive_types5` | Arrays and collections |  | |
| Primitive types | `primitive_types6` | Arrays and collections |  | |
| Vecs | `vecs1` | Arrays and collections |  | |
| Vecs | `vecs2` | Arrays and collections | Iterators and closures | |
| Move semantics | `move_semantics1` | Ownership and moves |  | |
| Move semantics | `move_semantics2` | Ownership and moves |  | |
| Move semantics | `move_semantics3` | Ownership and moves | Variables and mutability | |
| Move semantics | `move_semantics4` | Borrowing and references | Ownership and moves | |
| Move semantics | `move_semantics5` | Borrowing and references | Ownership and moves, Pointers and references | |
| Structs | `structs1` | Structs, enums and matching |  | |
| Structs | `structs2` | Structs, enums and matching |  | |
| Structs | `structs3` | Structs, enums and matching | Functions | |
| Enums | `enums1` | Structs, enums and matching |  | |
| Enums | `enums2` | Structs, enums and matching |  | |
| Enums | `enums3` | Structs, enums and matching | Control flow | |
| Strings | `strings1` | Strings and text | Ownership and moves | |
| Strings | `strings2` | Strings and text | Borrowing and references | |
| Strings | `strings3` | Strings and text |  | |
| Strings | `strings4` | Strings and text | Ownership and moves | |
| Modules | `modules1` | Modules and visibility |  | |
| Modules | `modules2` | Modules and visibility |  | |
| Modules | `modules3` | Modules and visibility |  | |
| Hashmaps | `hashmaps1` | Arrays and collections |  | |
| Hashmaps | `hashmaps2` | Arrays and collections |  | |
| Hashmaps | `hashmaps3` | Arrays and collections | Structs, enums and matching | |
| Quiz 2 | `quiz2` | Strings and text | Arrays and collections, Structs, enums and matching | |
| Options | `options1` | Absent values |  | |
| Options | `options2` | Absent values | Control flow | |
| Options | `options3` | Absent values | Borrowing and references | |
| Error handling | `errors1` | Error handling |  | |
| Error handling | `errors2` | Error handling | Conversions | |
| Error handling | `errors3` | Error handling |  | |
| Error handling | `errors4` | Error handling | Structs, enums and matching | |
| Error handling | `errors5` | Error handling | Generics and traits, Smart pointers | |
| Error handling | `errors6` | Error handling | Conversions | |
| Generics | `generics1` | Generics and traits | Arrays and collections | |
| Generics | `generics2` | Generics and traits | Structs, enums and matching | |
| Traits | `traits1` | Generics and traits |  | |
| Traits | `traits2` | Generics and traits |  | |
| Traits | `traits3` | Generics and traits |  | |
| Traits | `traits4` | Generics and traits |  | |
| Traits | `traits5` | Generics and traits |  | |
| Quiz 3 | `quiz3` | Generics and traits | Structs, enums and matching | |
| Lifetimes | `lifetimes1` | Lifetimes | Borrowing and references | |
| Lifetimes | `lifetimes2` | Lifetimes | Borrowing and references | |
| Lifetimes | `lifetimes3` | Lifetimes | Structs, enums and matching | |
| Tests | `tests1` | Testing |  | |
| Tests | `tests2` | Testing |  | |
| Tests | `tests3` | Testing | Error handling | |
| Iterators | `iterators1` | Iterators and closures |  | |
| Iterators | `iterators2` | Iterators and closures | Strings and text | |
| Iterators | `iterators3` | Iterators and closures | Error handling | |
| Iterators | `iterators4` | Iterators and closures |  | |
| Iterators | `iterators5` | Iterators and closures | Arrays and collections | |
| Smart pointers | `smart_pointers1` | Smart pointers | Heap memory | |
| Smart pointers | `smart_pointers2` | Smart pointers | Ownership and moves | |
| Smart pointers | `smart_pointers3` | Smart pointers | Threads and shared state | |
| Smart pointers | `smart_pointers4` | Smart pointers | Borrowing and references | |
| Threads | `threads1` | Threads and shared state |  | |
| Threads | `threads2` | Threads and shared state | Smart pointers | |
| Threads | `threads3` | Threads and shared state |  | |
| Macros | `macros1` | Macros and the preprocessor |  | |
| Macros | `macros2` | Macros and the preprocessor |  | |
| Macros | `macros3` | Macros and the preprocessor | Modules and visibility | |
| Macros | `macros4` | Macros and the preprocessor |  | |
| Clippy | `clippy1` | Testing | Numbers and their types | |
| Clippy | `clippy2` | Testing | Absent values | |
| Clippy | `clippy3` | Testing | Absent values | |
| Conversions | `conversions1` | Conversions | Numbers and their types | |
| Conversions | `conversions2` | Conversions | Generics and traits | |
| Conversions | `conversions3` | Conversions | Error handling | |
| Conversions | `conversions4` | Conversions | Error handling | |
| Conversions | `conversions5` | Conversions | Borrowing and references | |
| Async | `async1` | Async code | Threads and shared state | |

## Clings

| Lesson | Exercise | Main concept | Also | OK? |
|---|---|---|---|---|
| Intro | `start` | Functions |  | |
| Intro | `comments` | Macros and the preprocessor |  | |
| Variables | `declaration` | Variables and mutability |  | |
| Variables | `initialization` | Variables and mutability | Undefined behaviour | |
| Variables | `const` | Variables and mutability |  | |
| Types | `overflow` | Numbers and their types | Undefined behaviour | |
| Types | `casting` | Numbers and their types |  | |
| Types | `signed_unsigned` | Numbers and their types | Bits and bytes | |
| Types | `integer_promotions` | Numbers and their types | Bits and bytes | |
| Fixed width ints | `int_types` | Numbers and their types |  | |
| Fixed width ints | `limits` | Numbers and their types |  | |
| String literals | `printing` | Strings and text | Input, output and files | |
| String literals | `assignment` | Strings and text | Pointers and references | |
| Input parsing | `fgets_basic` | Input, output and files | Strings and text | |
| Input parsing | `sscanf_numbers` | Input, output and files | Numbers and their types | |
| Simple structs | `definition` | Structs, enums and matching |  | |
| Simple structs | `access` | Structs, enums and matching |  | |
| Enums typedefs | `enum_def` | Structs, enums and matching |  | |
| Enums typedefs | `typedef_struct` | Structs, enums and matching |  | |
| Control flow | `switch_fallthrough` | Control flow |  | |
| Control flow | `loops` | Control flow | Variables and mutability | |
| Error handling | `errno_strerror` | Error handling |  | |
| Error handling | `return_codes` | Error handling | Pointers and references | |
| Functions | `prototypes` | Functions |  | |
| Functions | `pass_by_value` | Functions | Pointers and references | |
| Pointers | `address_of` | Pointers and references |  | |
| Pointers | `deref` | Pointers and references |  | |
| Pointers | `const_pointers` | Pointers and references |  | |
| Pointers | `const_qualifiers` | Pointers and references | Functions | |
| Ptr structs | `dot_arrow` | Pointers and references | Structs, enums and matching | |
| Arrays | `decay` | Arrays and collections | Pointers and references | |
| Arrays | `out_of_bounds` | Arrays and collections | Undefined behaviour | |
| Arrays | `bounds_checked` | Arrays and collections | Undefined behaviour | |
| Arrays | `array_pointer_equiv` | Arrays and collections | Pointers and references | |
| Arrays | `vla_params` | Arrays and collections | Functions | |
| Pointer arithmetic | `increment` | Pointers and references | Arrays and collections | |
| Pointer arithmetic | `distance` | Pointers and references |  | |
| String manipulation | `terminator` | Strings and text | Undefined behaviour | |
| String manipulation | `string_libs` | Strings and text |  | |
| String manipulation | `strlen_vs_sizeof` | Strings and text | Memory layout | |
| String manipulation | `strncpy_termination` | Strings and text | Undefined behaviour | |
| String manipulation | `strncat_remaining` | Strings and text |  | |
| String manipulation | `memcmp_vs_strcmp` | Strings and text | Memory layout | |
| String manipulation | `strchr_strrchr` | Strings and text | Pointers and references | |
| Malloc free | `heap_alloc` | Heap memory | Pointers and references | |
| Malloc free | `memory_leak` | Heap memory | Ownership and moves | |
| Malloc free | `calloc_vs_malloc` | Heap memory |  | |
| Realloc | `resize` | Heap memory | Pointers and references | |
| Realloc | `flexible_array` | Heap memory | Memory layout, Structs, enums and matching | |
| Realloc | `safe_realloc` | Heap memory | Error handling | |
| Memory layout | `offsetof` | Memory layout | Structs, enums and matching | |
| Memory layout | `padding_calc` | Memory layout |  | |
| Memory layout | `padding` | Memory layout | Structs, enums and matching | |
| Double pointers | `modify_ptr` | Pointers and references | Heap memory | |
| Double pointers | `2d_arrays` | Pointers and references | Heap memory, Arrays and collections | |
| Command line args | `argc_argv` | Input, output and files | Pointers and references | |
| Macros | `syntax` | Macros and the preprocessor |  | |
| Macros | `side_effects` | Macros and the preprocessor |  | |
| Macros | `do_while` | Macros and the preprocessor |  | |
| Macros | `stringify` | Macros and the preprocessor |  | |
| Macros | `token_paste` | Macros and the preprocessor |  | |
| Macros | `variadic_log` | Macros and the preprocessor | Input, output and files | |
| Preprocessor | `ifdef` | Macros and the preprocessor |  | |
| Files | `fopen` | Input, output and files | Error handling | |
| Files | `binary_io` | Input, output and files | Memory layout | |
| Files | `text_io` | Input, output and files | Strings and text | |
| Unions bitfields | `union_type` | Memory layout | Bits and bytes | |
| Unions bitfields | `bitmasks` | Bits and bytes |  | |
| Linkage | `static` | Linking and storage |  | |
| Linkage | `persistence` | Linking and storage | Variables and mutability | |
| Linkage | `extern` | Linking and storage |  | |
| Linkage | `static_local` | Linking and storage | Variables and mutability | |
| Function pointers | `callback` | Function pointers and callbacks |  | |
| Function pointers | `qsort` | Function pointers and callbacks | Structs, enums and matching | |
| Function pointers | `void_pointer` | Function pointers and callbacks | Pointers and references | |
| Function pointers | `callback_ctx` | Function pointers and callbacks | Pointers and references | |
| Variadic functions | `sum` | Functions | Function pointers and callbacks | |
| Undefined behavior | `dangling` | Undefined behaviour | Pointers and references, Lifetimes | |
| Undefined behavior | `use_after_free` | Undefined behaviour | Heap memory | |
| Undefined behavior | `shift_ub` | Undefined behaviour | Bits and bytes | |

## Explainers

From `backend/exercises/explainers.json`.

| Explainer | Concepts |
|---|---|
| data-types | Numbers and their types, Memory layout |
| optimizer | Undefined behaviour, Numbers and their types |
| lifetimes | Lifetimes, Borrowing and references |
| padding | Memory layout, Structs, enums and matching |
| numbers | Bits and bytes, Numbers and their types, Conversions |
| ownership | Ownership and moves, Heap memory, Smart pointers |
| types | Numbers and their types, Strings and text |
| ffi | Linking and storage, Functions, Memory layout |
| threads | Threads and shared state, Undefined behaviour |
| deadlock | Threads and shared state |
| linking | Linking and storage, Macros and the preprocessor, Modules and visibility |
| embedded | Bits and bytes, Undefined behaviour, Memory layout |
