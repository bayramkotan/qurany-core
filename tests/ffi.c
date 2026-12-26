/* cc tests/ffi.c -Iinclude -Ltarget/release -lqurany -o ffi */
#include <stdio.h>
#include <string.h>

#include "qurany.h"

static int has(const char *request, const char *want) {
    char *answer = qurany_call(request);
    int ok = answer && strstr(answer, want) != NULL;
    if (!ok) fprintf(stderr, "%s\n  gave %.300s\n", request ? request : "NULL", answer ? answer : "NULL");
    qurany_free(answer);
    return ok;
}

int main(void) {
    int ok = has("{\"run\": \"ref.id\", \"with\": {\"ref\": \"2:255\"}}", "262")
        & has("{\"cli\": [\"112\"], \"lang\": \"tr\"}", "112:4")
        & has("{\"run\": \"nope\"}", "\"code\":\"command\"")
        & has("{", "\"code\":\"json\"")
        & has(NULL, "error");
    qurany_free(NULL);
    puts(ok ? "c ok" : "c failed");
    return !ok;
}
