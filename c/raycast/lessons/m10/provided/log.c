// log.c: debug messages (M10).

#include "log.h"
#include <stdarg.h>

static FILE *log_out = NULL;     // NULL = stderr

void log_set_output(FILE *f) {
    log_out = f;
}

// TODO(you): log_debug. Write "[debug] ", then the message (vfprintf with a va_list, lesson
// m10_2), then "\n", all to (log_out != NULL ? log_out : stderr).
void log_debug(const char *fmt, ...) {
    (void)fmt;
}
