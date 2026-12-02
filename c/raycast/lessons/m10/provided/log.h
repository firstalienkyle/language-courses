// log.h: debug messages, like printf, with "[debug] " in front and a newline added.

#ifndef LOG_H
#define LOG_H

#include <stdio.h>

// Where log_debug writes. NULL means stderr (the default). (Written for you: the tests use it.)
void log_set_output(FILE *f);

// log_debug("x=%d name=%s", 3, "abc") writes   [debug] x=3 name=abc   and a newline.
void log_debug(const char *fmt, ...);

#endif
