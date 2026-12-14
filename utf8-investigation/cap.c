// Copyright Kani Contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT

// Check CBMC's machine configuration independently of Kani's supported targets.
extern __CPROVER_thread_local __CPROVER_size_t __CPROVER_max_malloc_size;

int main(void) {
    __CPROVER_assert(sizeof(void *) * 8 == WIDTH, "pointer width");
    __CPROVER_assert(__CPROVER_max_malloc_size == ((__CPROVER_size_t)1 << (WIDTH - BITS - 1)),
                      "allocation cap");
}
