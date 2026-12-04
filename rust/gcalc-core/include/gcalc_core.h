#ifndef GCALC_CORE_H
#define GCALC_CORE_H

#include <stddef.h>

#ifdef __cplusplus
extern "C" {
#endif

/* Version of the gcalc-core Rust library (static string). */
const char *gcalc_version(void);

/*
 * Evaluate an expression (UTF-8, null-terminated).
 *
 * Returns a newly allocated result string on success, or NULL on error.
 * The caller owns the returned string and must release it with
 * gcalc_string_free().
 */
char *gcalc_eval(const char *expression);

/*
 * Return the last error message for the calling thread, or NULL if the last
 * evaluation succeeded. The caller owns the returned string and must release
 * it with gcalc_string_free().
 */
char *gcalc_last_error(void);

/* Free a string returned by gcalc_eval() or gcalc_last_error(). */
void gcalc_string_free(char *text);

#ifdef __cplusplus
}
#endif

#endif /* GCALC_CORE_H */
