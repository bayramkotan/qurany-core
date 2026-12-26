/* qurany for C and every language that can call C.
 *
 *   char *answer = qurany_call("{\"run\": \"ayah.show\", \"with\": {\"ref\": \"2:255\"}}");
 *   ...                      // {"ok": {"ayahs": [...]}} or {"error": {"code": ..., "message": ...}}
 *   qurany_free(answer);
 *
 * Requests: {"run": command, "with": {options}}, {"cli": ["2:255"], "lang": "tr"}, {"add_meal": {...}}.
 * All text is UTF-8. Both functions may be called from any thread. */
#ifndef QURANY_H
#define QURANY_H

#ifdef __cplusplus
extern "C" {
#endif

char *qurany_call(const char *request);
void qurany_free(char *answer);

#ifdef __cplusplus
}
#endif

#endif
