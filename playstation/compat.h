#pragma once
#if defined(ANIME_PS5)
// The SDK's stdlib.h omits the standard allocator declarations.
// The application requires an ordinary user-space C runtime at link time.
#include <stddef.h>
#include <sys/cdefs.h>
// SDK string.h marks memory writes as pure. Keep those writes observable.
#pragma push_macro("__pure")
#undef __pure
#define __pure
#include <string.h>
#pragma pop_macro("__pure")
void *malloc(size_t);
void free(void *);
#endif
