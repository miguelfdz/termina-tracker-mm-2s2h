#ifndef TERMINA_STORAGE_H
#define TERMINA_STORAGE_H
#include <stdbool.h>
#include <stddef.h>

enum { PATH_SIZE = 512, MAX_SAVES = 128 };

typedef struct {
    char path[PATH_SIZE];
    unsigned slot;
    bool backup;
} SaveEntry;

typedef struct {
    SaveEntry data[MAX_SAVES];
    size_t count;
    bool truncated;
} Saves;

bool engine_start(void);
void engine_stop(void);
bool is_ship_save(const char *path);
char *get_report(const char *path, const char **error, bool english);
Saves scan_saves(const char *folder);
#endif
