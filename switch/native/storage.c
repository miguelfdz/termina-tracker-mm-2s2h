#include "storage.h"
#include "tracker.h"
#include <ctype.h>
#include <dirent.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <strings.h>
#include <sys/stat.h>

#ifdef _WIN32
#include "windows_paths.h"
typedef struct _stat64 FileStatus;
typedef _WDIR SaveDir;
typedef struct _wdirent SaveDirEntry;

static FILE *open_save_file(const char *path) {
    wchar_t wide[PATH_SIZE];
    return wide_path(path, wide, PATH_SIZE) ? _wfopen(wide, L"rb") : NULL;
}

static int file_status(const char *path, FileStatus *status) {
    wchar_t wide[PATH_SIZE];
    return wide_path(path, wide, PATH_SIZE) ? _wstat64(wide, status) : -1;
}

static SaveDir *open_save_dir(const char *path) {
    wchar_t wide[PATH_SIZE];
    return wide_path(path, wide, PATH_SIZE) ? _wopendir(wide) : NULL;
}
#define read_save_dir _wreaddir
#define close_save_dir _wclosedir
#else
typedef struct stat FileStatus;
typedef DIR SaveDir;
typedef struct dirent SaveDirEntry;

static FILE *open_save_file(const char *path) { return fopen(path, "rb"); }
#define file_status stat
#define open_save_dir opendir
#define read_save_dir readdir
#define close_save_dir closedir
#endif

static w2c_tracker engine;
static bool started;

bool engine_start(void) {
    wasm_rt_init();
    wasm2c_tracker_instantiate(&engine);
    started = true;
    return true;
}

void engine_stop(void) {
    if (started) {
        wasm2c_tracker_free(&engine);
        wasm_rt_free();
        started = false;
    }
}

static bool load_input(const char *path, const char **error, bool english) {
    FILE *file = open_save_file(path);
    if (file == NULL) {
        *error = english ? "Could not open the save." : "No se pudo abrir la partida.";
        return false;
    }
    long size = -1;
    if (fseek(file, 0, SEEK_END) == 0) size = ftell(file);
    if (size <= 0 || size > 2 * 1024 * 1024 || fseek(file, 0, SEEK_SET) != 0) {
        fclose(file);
        *error = english ? "The file is empty, unreadable or larger than 2 MiB."
                         : "El archivo está vacío, es ilegible o supera 2 MiB.";
        return false;
    }
    uint32_t address = w2c_tracker_tracker_input(&engine, (uint32_t)size);
    wasm_rt_memory_t *memory = w2c_tracker_memory(&engine);
    bool loaded = address != 0 && (uint64_t)address + size <= memory->size
        && fread(memory->data + address, 1, (size_t)size, file) == (size_t)size
        && fgetc(file) == EOF && !ferror(file);
    fclose(file);
    if (!loaded) *error = english ? "The file changed or could not be read in full. Open it again."
                                  : "El archivo cambió o no se pudo leer completo. Vuelve a abrirlo.";
    return loaded;
}

bool is_ship_save(const char *path) {
    const char *error;
    return load_input(path, &error, false) && w2c_tracker_tracker_probe(&engine) == 1;
}

char *get_report(const char *path, const char **error, bool english) {
    if (!load_input(path, error, english)) return NULL;
    uint32_t address = w2c_tracker_tracker_report(&engine, english);
    wasm_rt_memory_t *memory = w2c_tracker_memory(&engine);
    if (address >= memory->size) {
        *error = english ? "Unreadable engine report." : "Informe del motor ilegible.";
        return NULL;
    }
    const char *text = (const char *)memory->data + address;
    const char *end = memchr(text, '\0', memory->size - address);
    if (end == NULL) {
        *error = english ? "Incomplete engine report." : "Informe del motor incompleto.";
        return NULL;
    }
    size_t length = (size_t)(end - text);
    char *copy = malloc(length + 1);
    if (copy == NULL) {
        *error = english ? "Out of memory while displaying the report." : "Sin memoria para mostrar el informe.";
        return NULL;
    }
    memcpy(copy, text, length + 1);
    return copy;
}

static bool save_name(const char *name, unsigned *slot, bool *backup) {
    if (strncasecmp(name, "file", 4) != 0 || !isdigit((unsigned char)name[4])) return false;
    char *end;
    unsigned long number = strtoul(name + 4, &end, 10);
    if (number < 1 || number > 9999) return false;
    *slot = (unsigned)number;
    *backup = strcasecmp(end, "backup.json") == 0;
    return *backup || strcasecmp(end, ".json") == 0;
}

static bool known_install(const char *directory) {
    const char *last = strrchr(directory, '/');
    if (last == NULL || strcasecmp(last + 1, "saves") != 0) return false;
    const char *markers[] = {"2ship.nro", "2ship.o2r"};
    for (size_t i = 0; i < sizeof(markers) / sizeof(markers[0]); ++i) {
        char path[PATH_SIZE];
        FileStatus status;
        int size = snprintf(path, sizeof(path), "%.*s/%s", (int)(last - directory), directory, markers[i]);
        if (size >= 0 && (size_t)size < sizeof(path) && file_status(path, &status) == 0 && S_ISREG(status.st_mode))
            return true;
    }
    return false;
}

static void scan_dir(Saves *saves, const char *directory, unsigned depth, unsigned *entries, size_t *bytes) {
    SaveDir *dir = open_save_dir(directory);
    if (dir == NULL) {
        saves->truncated = true;
        return;
    }
    bool installed = known_install(directory);
    for (SaveDirEntry *entry; (entry = read_save_dir(dir)) != NULL;) {
#ifdef _WIN32
        char name_buffer[PATH_SIZE];
        if (!utf8_path(entry->d_name, name_buffer, sizeof(name_buffer))) continue;
        const char *name = name_buffer;
#else
        const char *name = entry->d_name;
#endif
        if (name[0] == '.') continue;
        if (*entries == 0 || saves->count == MAX_SAVES) {
            saves->truncated = true;
            break;
        }
        --*entries;
        char path[PATH_SIZE];
        size_t length = strlen(directory);
        const char *separator = length > 0 && directory[length - 1] == '/' ? "" : "/";
        int size = snprintf(path, sizeof(path), "%s%s%s", directory, separator, name);
        if (size < 0 || (size_t)size >= sizeof(path)) {
            saves->truncated = true;
            continue;
        }
        FileStatus status;
        if (file_status(path, &status) != 0) continue;
        if (S_ISDIR(status.st_mode)) {
            if (depth > 0) scan_dir(saves, path, depth - 1, entries, bytes);
            else saves->truncated = true;
            continue;
        }
        if (!S_ISREG(status.st_mode)) continue;
        unsigned slot;
        bool backup;
        if (!save_name(name, &slot, &backup)) continue;
        if (!installed) {
            if (status.st_size <= 0 || status.st_size > 2 * 1024 * 1024) continue;
            if ((size_t)status.st_size > *bytes) {
                saves->truncated = true;
                continue;
            }
            *bytes -= (size_t)status.st_size;
            if (!is_ship_save(path)) continue;
        }
        SaveEntry *found = &saves->data[saves->count++];
        memcpy(found->path, path, (size_t)size + 1);
        found->slot = slot;
        found->backup = backup;
    }
    close_save_dir(dir);
}

static int save_order(const void *first, const void *second) {
    const SaveEntry *a = first;
    const SaveEntry *b = second;
    size_t folder_a = (size_t)(strrchr(a->path, '/') - a->path);
    size_t folder_b = (size_t)(strrchr(b->path, '/') - b->path);
    size_t common = folder_a < folder_b ? folder_a : folder_b;
    int folder = strncasecmp(a->path, b->path, common);
    if (folder != 0) return folder;
    if (folder_a != folder_b) return folder_a < folder_b ? -1 : 1;
    if (a->slot != b->slot) return a->slot < b->slot ? -1 : 1;
    if (a->backup != b->backup) return a->backup ? 1 : -1;
    return strcmp(a->path, b->path);
}

Saves scan_saves(const char *folder) {
    Saves saves = {0};
    unsigned entries = 3500;
    size_t bytes = 32 * 1024 * 1024;
    scan_dir(&saves, folder, 6, &entries, &bytes);
    qsort(saves.data, saves.count, sizeof(SaveEntry), save_order);
    return saves;
}
