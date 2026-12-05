#ifdef __SWITCH__
#include <switch.h>
#else
#define SDL_MAIN_HANDLED
#endif
#include <SDL2/SDL.h>
#include <SDL2/SDL_ttf.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include "storage.h"
#include "art.h"
#ifdef _WIN32
#include "windows_paths.h"
#include <commdlg.h>
#include <shellapi.h>
#include <SDL2/SDL_image.h>
#endif

enum { GROUPS = 8, WIDTH = 1280, HEIGHT = 720, MAX_CHECKS = 160, MAX_REQUIREMENTS = 7 };
static const char *groups[][2] = {
    {"Piezas de corazón", "Heart Pieces"}, {"Contenedores", "Heart Containers"},
    {"Canciones", "Songs"}, {"Máscaras", "Masks"}, {"Botellas", "Bottles"},
    {"Equipo", "Equipment"}, {"Grandes Hadas", "Great Fairies"}, {"Skulltulas", "Skulltulas"}
};
static const char *regions[][2] = {
    {"", ""}, {"Ciudad Reloj", "Clock Town"}, {"Campo de Términa", "Termina Field"},
    {"Pantano del Sur y Bosque Catarata", "Southern Swamp & Woodfall"},
    {"Montaña y Pico Nevado", "Mountain & Snowhead"}, {"Rancho Romani", "Romani Ranch"},
    {"Gran Bahía", "Great Bay"}, {"Fortaleza Pirata", "Pirates’ Fortress"},
    {"Ikana", "Ikana"}, {"Luna", "Moon"}
};
enum { REGION_COUNT = sizeof(regions) / sizeof(regions[0]) };
static const SDL_Color ivory = {243, 233, 215, 255}, muted = {185, 179, 202, 255};
static const SDL_Color gold = {247, 194, 110, 255}, green = {151, 219, 184, 255};
static const SDL_Color red = {255, 107, 123, 255};
static const SDL_Color ink = {22, 29, 53, 255}, panel = {35, 47, 77, 255};
static const SDL_Color selected_color = {55, 72, 105, 255};
static SDL_Renderer *renderer;
static TTF_Font *title_font, *body_font, *small_font;

typedef struct { char state; const char *label; } Requirement;
typedef struct {
    int group, region;
    char state;
    const char *name, *hint, *id, *requirements;
    const char *requirement_art[3];
    Requirement tracked_requirements[MAX_REQUIREMENTS];
} Check;
typedef struct {
    char name[20], day[32], rupees[12], pieces[20], masks[20], bottles[20];
    char bosses[5], fairy_rewards[5];
    int hearts;
    char piece_remainder;
    bool loaded, available;
} Profile;
typedef struct {
    char *parsed;
    const char *error, *source, *health, *pieces, *containers, *notice;
    Check checks[MAX_CHECKS];
    int count;
    Profile profile;
} Report;

static Saves saves;
static Profile previews[MAX_SAVES];
static Report report;
static int save_selected, check_selected, category;
static int hint_scroll, hint_scroll_limit;
static bool viewing, show_all, spoilers;
static bool english = true;
static const char *tr(const char *es, const char *en) { return english ? en : es; }
static char path[PATH_SIZE];
#ifdef __SWITCH__
static char root[PATH_SIZE] = "sdmc:/switch";
#define SAVE_TITLE tr("Partidas en la tarjeta SD", "Saves on the SD card")
#define OPEN_PATH tr("Y  Introducir ruta", "Y  Enter path")
#define LANGUAGE_KEY "−"
#define BACK_KEY "B"
#define SCROLL_HINT tr("ZL / ZR  Desplazar pista", "ZL / ZR  Scroll hint")
#else
static char root[PATH_SIZE] = "saves";
#define SAVE_TITLE tr("Partidas de 2Ship2Harkinian", "2Ship2Harkinian saves")
#define OPEN_PATH tr("O  Abrir JSON", "O  Open JSON")
#define LANGUAGE_KEY "F2"
#define BACK_KEY "Esc"
#define SCROLL_HINT tr("Re Pág / Av Pág  Desplazar pista", "PgUp / PgDn  Scroll hint")
#endif

enum { BTN_UP = 1, BTN_DOWN = 2, BTN_OPEN = 4, BTN_BACK = 8, BTN_PREV = 16,
       BTN_NEXT = 32, BTN_X = 64, BTN_Y = 128, BTN_SCROLL_UP = 256,
       BTN_SCROLL_DOWN = 512, BTN_PATH = 1024, BTN_LANGUAGE = 2048 };

static void box(int x, int y, int w, int h, SDL_Color color) {
    SDL_Rect rect = {x, y, w, h};
    SDL_SetRenderDrawColor(renderer, color.r, color.g, color.b, color.a);
    SDL_RenderFillRect(renderer, &rect);
}

typedef enum { HEART, MASK, BOTTLE, FAIRY, CLOCK, MAP, PERSON, COIN,
               SONG, GEAR, SPIDER, GROVE, PEAK, WAVE, TOWER } Icon;

// Original line-art symbols on a 24-unit grid, drawn without game assets.
static void icon(Icon type, int x, int y, int size, SDL_Color tint) {
    static const signed char heart[] = {12,21, 3,12, 3,7, 6,4, 9,4, 12,7, 15,4, 18,4, 21,7, 21,12, 12,21};
    static const signed char mask[] = {3,5, 12,7, 21,5, 20,15, 16,20, 8,20, 4,15, 3,5, -1, 7,11, 10,13, -1, 17,11, 14,13};
    static const signed char bottle[] = {9,3, 15,3, 15,8, 20,13, 20,19, 17,22, 7,22, 4,19, 4,13, 9,8, 9,3, -1, 7,15, 17,15};
    static const signed char fairy[] = {12,12, 6,4, 2,7, 4,14, 12,12, 18,4, 22,7, 20,14, 12,12, 8,20, 5,19, 12,12, 16,20, 19,19, 12,12};
    static const signed char clock[] = {12,2, 19,5, 22,12, 19,19, 12,22, 5,19, 2,12, 5,5, 12,2, -1, 12,6, 12,12, 16,15};
    static const signed char map[] = {12,22, 5,12, 5,7, 8,3, 16,3, 19,7, 19,12, 12,22, -1, 10,8, 14,8, 14,12, 10,12, 10,8};
    static const signed char person[] = {9,4, 15,4, 17,7, 15,11, 9,11, 7,7, 9,4, -1, 3,21, 5,17, 9,14, 15,14, 19,17, 21,21};
    static const signed char coin[] = {12,2, 21,9, 20,15, 12,22, 4,15, 3,9, 12,2, -1, 8,13, 16,13};
    static const signed char song[] = {9,18, 9,7, 20,4, 20,15, 16,17, 13,15, 16,12, 20,15, -1, 9,18, 5,21, 2,19, 5,15, 9,18};
    static const signed char gear[] = {4,21, 17,8, 19,3, 21,5, 19,8, 6,21, 4,21, -1, 6,12, 12,18};
    static const signed char spider[] = {9,8, 15,8, 18,12, 15,17, 9,17, 6,12, 9,8, -1, 6,11, 3,6, -1, 6,15, 3,19, -1, 18,11, 21,6, -1, 18,15, 21,19};
    static const signed char grove[] = {12,21, 12,7, 9,3, 4,5, 4,11, 12,15, 20,11, 20,5, 15,3, 12,7};
    static const signed char peak[] = {2,18, 9,6, 12,12, 16,3, 22,18, 2,18, -1, 7,11, 10,11, 12,12};
    static const signed char wave[] = {2,15, 7,10, 13,9, 17,13, 22,12, -1, 2,19, 7,15, 12,14, 17,18, 22,16};
    static const signed char tower[] = {4,20, 4,11, 8,11, 8,4, 16,4, 16,11, 20,11, 20,20, 4,20, -1, 12,8, 12,17};
#define GLYPH(points) {points, sizeof(points)}
    const struct { const signed char *points; size_t count; } glyphs[] = {
        GLYPH(heart), GLYPH(mask), GLYPH(bottle), GLYPH(fairy), GLYPH(clock),
        GLYPH(map), GLYPH(person), GLYPH(coin), GLYPH(song), GLYPH(gear),
        GLYPH(spider), GLYPH(grove), GLYPH(peak), GLYPH(wave), GLYPH(tower)
    };
#undef GLYPH
    SDL_SetRenderDrawColor(renderer, tint.r, tint.g, tint.b, tint.a);
    const signed char *points = glyphs[type].points;
    bool connected = false;
    int px = 0, py = 0;
    for (size_t i = 0; i < glyphs[type].count;) {
        if (points[i] < 0) { connected = false; ++i; continue; }
        int nx = x + points[i++] * size / 24;
        int ny = y + points[i++] * size / 24;
        if (connected) {
            SDL_RenderDrawLine(renderer, px, py, nx, ny);
            SDL_RenderDrawLine(renderer, px + 1, py, nx + 1, ny);
        }
        px = nx;
        py = ny;
        connected = true;
    }
}

static Icon category_icon(int group) {
    const Icon icons[] = {HEART, HEART, SONG, MASK, BOTTLE, GEAR, FAIRY, SPIDER};
    return icons[group];
}

static int text(TTF_Font *font, const char *value, int x, int y, int max_width,
                SDL_Color color, bool wrap) {
    if (value == NULL || *value == '\0') return 0;
    SDL_Surface *surface = wrap
        ? TTF_RenderUTF8_Blended_Wrapped(font, value, color, (Uint32)max_width)
        : TTF_RenderUTF8_Blended(font, value, color);
    if (surface == NULL) return 0;
    int height = surface->h;
    SDL_Texture *texture = SDL_CreateTextureFromSurface(renderer, surface);
    if (texture != NULL) {
        int width = surface->w < max_width ? surface->w : max_width;
        SDL_Rect crop = {0, 0, width, surface->h};
        SDL_Rect target = {x, y, width, surface->h};
        SDL_RenderCopy(renderer, texture, &crop, &target);
        SDL_DestroyTexture(texture);
    }
    SDL_FreeSurface(surface);
    return height;
}

static void parse_report(Report *dest, const char *file) {
    free(dest->parsed);
    *dest = (Report){0};
    dest->parsed = get_report(file, &dest->error, english);
    if (dest->parsed == NULL) return;
    char *next_line;
    for (char *line = strtok_r(dest->parsed, "\n", &next_line); line != NULL;
         line = strtok_r(NULL, "\n", &next_line)) {
        char *fields[13] = {line};
        int count = 1;
        for (char *tab = strchr(line, '\t'); tab != NULL && count < 13;
             tab = strchr(tab + 1, '\t')) {
            *tab = '\0';
            fields[count++] = tab + 1;
        }
        if (count == 2 && strcmp(fields[0], "ERROR") == 0) {
            dest->error = fields[1];
            return;
        }
        if (count == 5 && strcmp(fields[0], "REPORT") == 0) {
            dest->source = fields[1];
            dest->health = fields[2];
            dest->pieces = fields[3];
            dest->containers = fields[4];
        } else if (count == 11 && strcmp(fields[0], "PROFILE") == 0) {
            Profile *profile = &dest->profile;
#define COPY(member, index) snprintf(profile->member, sizeof(profile->member), "%s", fields[index])
            COPY(name, 1);
            COPY(day, 2);
            profile->hearts = atoi(fields[3]);
            profile->piece_remainder = fields[4][0];
            COPY(rupees, 5);
            COPY(pieces, 6);
            COPY(masks, 7);
            COPY(bottles, 8);
            COPY(bosses, 9);
            COPY(fairy_rewards, 10);
#undef COPY
            profile->available = true;
        } else if (count == 2 && strcmp(fields[0], "NOTICE") == 0) {
            dest->notice = fields[1];
        } else if (count == 9 && dest->count < MAX_CHECKS) {
            int group = fields[0][0] - '0';
            if (group >= 0 && group < GROUPS) {
                Check *check = &dest->checks[dest->count++];
                *check = (Check){.group = group, .state = fields[1][0], .name = fields[2],
                                 .hint = fields[3], .id = fields[4], .requirements = fields[5]};
                int region = atoi(fields[8]);
                if (region > 0 && region < REGION_COUNT)
                    check->region = region;
                char *remaining;
                char *art = strtok_r(fields[6], ",", &remaining);
                for (int i = 0; i < 3 && art != NULL; ++i) {
                    check->requirement_art[i] = art;
                    art = strtok_r(NULL, ",", &remaining);
                }
                char *entry = strtok_r(fields[7], "|", &remaining);
                for (int i = 0; i < MAX_REQUIREMENTS && entry != NULL; ++i) {
                    check->tracked_requirements[i] = (Requirement){entry[0], entry + 1};
                    entry = strtok_r(NULL, "|", &remaining);
                }
            }
        }
    }
    if (dest->source == NULL) dest->error = tr("El motor no devolvió un resumen.", "The engine returned no summary.");
}

static void open_save(const char *file) {
    snprintf(path, sizeof(path), "%s", file);
    parse_report(&report, path);
    category = check_selected = 0;
    hint_scroll = hint_scroll_limit = 0;
    viewing = true;
    spoilers = show_all = false;
}

static int visible_checks(int indexes[MAX_CHECKS]) {
    int count = 0;
    for (int i = 0; i < report.count; ++i) {
        Check *check = &report.checks[i];
        if ((category == 0 || category == check->group + 1) && (show_all || check->state != '+'))
            indexes[count++] = i;
    }
    return count;
}

static void select_language(bool use_english) {
    if (english == use_english) return;
    english = use_english;
    memset(previews, 0, sizeof(previews));
    if (viewing) {
        parse_report(&report, path);
        int indexes[MAX_CHECKS];
        int count = visible_checks(indexes);
        if (check_selected >= count) check_selected = count > 0 ? count - 1 : 0;
        hint_scroll = hint_scroll_limit = 0;
    }
}

static const SDL_Rect language_buttons[] = {{1108, 43, 60, 42}, {1176, 43, 60, 42}};

static void heading(const char *subtitle, const char *context) {
    draw_atmosphere(renderer, WIDTH, HEIGHT);
    box(40, 33, 5, 65, gold);
    text(title_font, "Termina Tracker", 60, 21, 750, ivory, false);
    text(small_font, subtitle, 62, 76, 700, gold, false);
    text(small_font, context, 543, 54, 390, muted, false);
    text(small_font, tr("Idioma", "Language"), 944, 51, 140, muted, false);
    text(small_font, LANGUAGE_KEY, 1063, 51, 42, gold, false);
    for (int i = 0; i < 2; ++i) {
        SDL_Rect button = language_buttons[i];
        bool active = i == english;
        draw_panel(renderer, button, active ? selected_color : panel, 8);
        text(small_font, i == 0 ? "ES" : "EN", button.x + 15, button.y + 7, 36,
             active ? gold : ivory, false);
    }
}

static void footer(const char *controls) {
    box(40, 643, 1200, 1, selected_color);
    text(small_font, controls, 44, 662, 1188, muted, false);
}

static const Profile *preview_at(int index) {
    Profile *profile = &previews[index];
    if (!profile->loaded) {
        Report decoded = {0};
        parse_report(&decoded, saves.data[index].path);
        *profile = decoded.profile;
        profile->loaded = true;
        free(decoded.parsed);
    }
    return profile;
}

static void stat_tile(const char *art, Icon symbol, int x, const char *label, const char *value) {
    draw_panel(renderer, (SDL_Rect){x, 240, 198, 84}, ink, 12);
    if (!draw_item_art(renderer, art, x + 8, 251, 38, true))
        icon(symbol, x + 14, 254, 24, gold);
    text(small_font, label, x + 46, 248, 147, muted, false);
    text(body_font, value, x + 46, 278, 147, ivory, false);
}

static void draw_reward_mark(char state, int x, int y) {
    if (state != '+' && state != '-') {
        text(small_font, "?", x + 3, y - 5, 24, muted, false);
        return;
    }
    SDL_Color tint = state == '+' ? green : red;
    SDL_SetRenderDrawColor(renderer, tint.r, tint.g, tint.b, tint.a);
    for (int offset = 0; offset < 2; ++offset) {
        if (state == '+') {
            SDL_Point points[] = {{x, y + 9 + offset}, {x + 6, y + 15 + offset}, {x + 19, y + 2 + offset}};
            SDL_RenderDrawLines(renderer, points, 3);
        } else {
            SDL_RenderDrawLine(renderer, x + 2, y + 3 + offset, x + 16, y + 17 + offset);
            SDL_RenderDrawLine(renderer, x + 2, y + 17 + offset, x + 16, y + 3 + offset);
        }
    }
}

static void draw_save_profile(const Profile *profile, const SaveEntry *save) {
    draw_panel(renderer, (SDL_Rect){518, 126, 722, 502}, panel, 18);
    if (!profile->available) {
        text(body_font, tr("Sin vista previa", "Preview unavailable"), 550, 158, 640, ivory, false);
        text(small_font, tr("Abre la partida para ver los detalles o el motivo del error.",
                           "Open the save to view its details or the error."), 550, 207, 640, muted, true);
        return;
    }
    const char *name = profile->name[0] ? profile->name : tr("Sin nombre", "Unnamed");
    icon(PERSON, 550, 145, 36, gold);
    text(title_font, name, 603, 132, 600, ivory, false);
    icon(CLOCK, 550, 194, 25, gold);
    text(small_font, profile->day, 584, 191, 190, ivory, false);
    if (!draw_rupee_art(renderer, (SDL_Rect){785, 192, 14, 26}))
        icon(COIN, 780, 194, 24, green);
    text(small_font, profile->rupees, 810, 191, 75, muted, false);

    if (profile->hearts >= 3 && profile->hearts <= 20) {
        for (int i = 0; i < profile->hearts; ++i) {
            int x = 895 + (i % 10) * 26;
            int y = 182 + (i / 10) * 26;
            if (!draw_item_art(renderer, "heart-container-icon", x, y, 25, true))
                icon(HEART, x + 2, y + 2, 21, (SDL_Color){251, 117, 133, 255});
        }
        if (profile->piece_remainder >= '1' && profile->piece_remainder <= '3') {
            char quarters[] = "+ 0/4";
            quarters[2] = profile->piece_remainder;
            text(small_font, quarters, 1163, 195, 65, muted, false);
        } else if (profile->piece_remainder != '0') {
            text(small_font, "+ ?", 1163, 195, 65, muted, false);
        }
    } else {
        text(small_font, tr("Vida indeterminada", "Health undetermined"), 895, 191, 280, muted, false);
    }

    stat_tile("heart-piece-icon", HEART, 550, tr("Piezas", "Heart Pieces"), profile->pieces);
    stat_tile("deku-mask", MASK, 759, tr("Máscaras", "Masks"), profile->masks);
    stat_tile("beaver-race-bottle", BOTTLE, 968, tr("Botellas", "Bottles"), profile->bottles);

    static const char *boss_ids[] = {
        "woodfall-temple-boss-container", "snowhead-temple-boss-heart-container",
        "great-bay-temple-boss-heart-container", "stone-tower-temple-inverted-boss-heart-container"
    };
    static const Icon sigils[] = {GROVE, PEAK, WAVE, TOWER};
    static const struct { const char *es, *en, *reward; SDL_Color fairy; } temples[] = {
        {"Bosque Catarata", "Woodfall", "woodfall-fairy-spin", {255, 150, 205, 255}},
        {"Pico Nevado", "Snowhead", "snowhead-fairy-magic", {152, 230, 116, 255}},
        {"Gran Bahía", "Great Bay", "great-bay-fairy-defense", {180, 155, 255, 255}},
        {"Torre de Piedra", "Stone Tower", "ikana-fairy-sword", {255, 236, 127, 255}},
    };
    text(small_font, tr("Reliquias de jefes", "Boss remains"), 550, 337, 620, gold, false);
    for (int i = 0; i < 4; ++i) {
        int x = 550 + i * 161 + 29;
        char state = profile->bosses[i];
        if (state == '+' || state == '-') {
            if (!draw_item_art(renderer, boss_ids[i], x, 365, 74, state == '+') && state == '+')
                icon(sigils[i], x + 10, 373, 54, green);
        } else {
            text(body_font, "?", x + 30, 383, 28, muted, false);
        }
    }

    text(small_font, tr("Recompensas de las Grandes Hadas", "Great Fairy rewards"), 550, 453, 620, gold, false);
    for (int i = 0; i < 4; ++i) {
        int x = 550 + i * 161;
        text(small_font, tr(temples[i].es, temples[i].en), x, 488, 155, ivory, false);
        if (!draw_item_art(renderer, temples[i].reward, x + 16, 514, 43, true) &&
            !draw_tinted_item_art(renderer, "stray-fairy-icon", x + 16, 514, 43, temples[i].fairy))
            icon(FAIRY, x + 21, 521, 32, temples[i].fairy);
        draw_reward_mark(profile->fairy_rewards[i], x + 68, 525);
    }
    icon(MAP, 550, 581, 22, gold);
    text(small_font, save->path, 582, 577, 636, muted, false);
}

static void draw_saves(void) {
    const char *status = saves.truncated ? tr("Búsqueda parcial", "Partial search") : tr("Solo lectura", "Read only");
    heading(SAVE_TITLE, status);
    if (saves.count == 0) {
        draw_panel(renderer, (SDL_Rect){40, 126, 1200, 502}, panel, 18);
        text(body_font, tr("No se encontraron partidas de 2S2H.", "No 2S2H saves found."), 66, 158, 1112, ivory, false);
        text(small_font, OPEN_PATH, 66, 204, 1112, muted, true);
    } else {
        draw_panel(renderer, (SDL_Rect){40, 126, 462, 502}, panel, 18);
        int top = save_selected >= 6 ? save_selected - 5 : 0;
        for (int i = top; i < (int)saves.count && i < top + 6; ++i) {
            const SaveEntry *save = &saves.data[i];
            const Profile *profile = preview_at(i);
            const char *name = profile->name[0] ? profile->name :
                profile->available ? tr("Sin nombre", "Unnamed") : tr("Partida sin vista previa", "Save preview unavailable");
            const char *slot = save->backup ? tr("Respaldo ", "Backup ") : tr("Ranura ", "Slot ");
            const char *filename = strrchr(save->path, '/');
            char label[PATH_SIZE];
            if (filename != NULL && filename > save->path + 1) {
                const char *folder = filename - 1;
                while (folder > save->path && folder[-1] != '/') --folder;
                if (folder > save->path + 1) {
                    const char *app = folder - 2;
                    while (app > save->path && app[-1] != '/') --app;
                    folder = app;
                }
                snprintf(label, sizeof(label), "%s%u  ·  %.*s",
                         slot, save->slot,
                         (int)(filename - folder), folder);
            } else {
                snprintf(label, sizeof(label), "%s%u", slot, save->slot);
            }
            int y = 139 + (i - top) * 78;
            if (i == save_selected) {
                box(54, y, 434, 70, selected_color);
                box(54, y, 4, 70, gold);
            }
            icon(PERSON, 68, y + 10, 25, i == save_selected ? gold : muted);
            text(body_font, name, 108, y + 2, 363, i == save_selected ? gold : ivory, false);
            text(small_font, label, 108, y + 38, 362, muted, false);
        }
        draw_save_profile(preview_at(save_selected), &saves.data[save_selected]);
    }
#ifdef __SWITCH__
    footer(tr("↑ ↓  Elegir       A  Abrir       X  Buscar       Y  Introducir ruta       +  Salir",
              "↑ ↓  Select       A  Open       X  Rescan       Y  Enter path       +  Quit"));
#else
    footer(tr("↑ ↓  Elegir       Intro  Abrir       F5  Buscar       O  Abrir JSON       Esc  Salir",
              "↑ ↓  Select       Enter  Open       F5  Rescan       O  Open JSON       Esc  Quit"));
#endif
}
static const char *state_name(char state) {
    if (state == '+') return tr("Recolectado", "Collected");
    if (state == '-') return tr("Pendiente", "Missing");
    return tr("Indeterminado", "Unknown");
}

static SDL_Color state_color(char state) {
    if (state == '+') return green;
    if (state == '-') return red;
    return muted;
}

static const char *art_key(const Check *check) {
    if (check->group == 0) return "heart-piece-icon";
    if (strcmp(check->id, "swamp-gallery-quiver") == 0 || strcmp(check->id, "town-gallery-quiver") == 0)
        return "quiver-icon";
    if (strcmp(check->id, "clock-town-fairy-mask") == 0) return "great-fairys-mask";
    if (strcmp(check->id, "swamp-spider-house-reward") == 0) return "mask-of-truth";
    return check->id;
}

static void draw_hint(const Check *check, int bottom) {
    const SDL_Rect viewport = {742, 339, 473, bottom - 339};
    SDL_RenderSetClipRect(renderer, &viewport);
    int y = 344 - hint_scroll;
    text(small_font, tr("Requisitos", "Requirements"), 742, y, 160, gold, false);
    for (int i = 0; i < 3 && check->requirement_art[i] != NULL; ++i)
        draw_item_art(renderer, check->requirement_art[i], 911 + i * 35, y - 3, 29, true);

    y += 33;
    if (check->tracked_requirements[0].label == NULL) {
        draw_reward_mark('?', 742, y + 4);
        y += text(small_font, check->requirements, 775, y, 427, ivory, true) + 5;
    } else {
        for (int i = 0; i < MAX_REQUIREMENTS && check->tracked_requirements[i].label; ++i) {
            const Requirement *requirement = &check->tracked_requirements[i];
            draw_reward_mark(requirement->state, 742, y + 4);
            y += text(small_font, requirement->label, 775, y, 427, ivory, true) + 5;
        }
    }
    y += 10;
    text(small_font, tr("Cómo conseguirlo", "How to get it"), 742, y, 460, gold, false);
    y += 29;
    y += text(small_font, check->hint, 742, y, 460, ivory, true);
    const int image_height = 138;
    if (draw_hint_image(renderer, check->id, (SDL_Rect){742, y + 10, 460, image_height}))
        y += 10 + image_height;
    SDL_RenderSetClipRect(renderer, NULL);
    hint_scroll_limit = y + hint_scroll > bottom ? y + hint_scroll - bottom : 0;
    if (hint_scroll_limit > 0)
        text(small_font, SCROLL_HINT, 742, bottom + 2, 460, muted, false);
}

typedef struct { int collected, total, unknown; } RegionProgress;

enum { SECTION_HEIGHT = 37, REGION_HEIGHT = 31 };

static bool starts_section(const Check *check, const Check *previous) {
    return category == 0 && (previous == NULL || previous->group != check->group);
}

static bool starts_region(const Check *check, const Check *previous) {
    return check->region != 0 && (previous == NULL || previous->region != check->region);
}

static int heading_height(const Check *check, const Check *previous) {
    return (starts_section(check, previous) ? SECTION_HEIGHT : 0) +
           (starts_region(check, previous) ? REGION_HEIGHT : 0);
}

static void draw_section(int group, int y) {
    box(54, y, 632, 31, ink);
    icon(category_icon(group), 67, y + 5, 20, gold);
    text(small_font, groups[group][english], 98, y + 2, 575, ivory, false);
}

static void draw_region(int region, RegionProgress progress, int y) {
    char count[40];
    if (progress.unknown > 0) {
        snprintf(count, sizeof(count), "%d/%d  ·  ?%d", progress.collected, progress.total, progress.unknown);
    } else {
        snprintf(count, sizeof(count), "%d/%d", progress.collected, progress.total);
    }
    SDL_Color color = gold;
    if (progress.collected == progress.total) color = green;
    else if (progress.collected == 0) color = progress.unknown > 0 ? muted : red;

    int width = 0;
    TTF_SizeUTF8(small_font, count, &width, NULL);
    int x = category == 0 ? 80 : 63;
    text(small_font, regions[region][english], x, y, 658 - x - width, gold, false);
    text(small_font, count, 673 - width, y, width, color, false);
}

static void draw_report(void) {
    heading(tr("Diario de progreso", "Progress journal"), report.source);
    icon(MAP, 59, 112, 20, gold);
    text(small_font, path, 87, 107, 1133, muted, false);
    if (report.error != NULL) {
        draw_panel(renderer, (SDL_Rect){40, 166, 1200, 446}, panel, 18);
        text(body_font, report.error, 62, 188, 1136, gold, true);
        footer(tr(BACK_KEY "  Volver a partidas", BACK_KEY "  Back to saves"));
        return;
    }
    char stats[180];
    snprintf(stats, sizeof(stats), tr("%s/52 piezas   •   %s/4 contenedores   •   %s",
                                     "%s/52 pieces   •   %s/4 containers   •   %s"),
             report.pieces, report.containers, report.health);
    text(small_font, stats, 60, 140, 1160, green, false);

    draw_panel(renderer, (SDL_Rect){40, 178, 660, 450}, panel, 18);
    draw_panel(renderer, (SDL_Rect){718, 178, 522, 450}, panel, 18);
    const char *current = category == 0 ? tr("Todas las categorías", "All categories") : groups[category - 1][english];
    char tab[120];
    snprintf(tab, sizeof(tab), "‹  %s  ›", current);
    text(body_font, tab, 58, 191, 622, gold, false);
    box(58, 235, 624, 1, selected_color);

    RegionProgress heart_progress[REGION_COUNT] = {0};
    int collected = 0, total = 0;
    for (int i = 0; i < report.count; ++i) {
        const Check *check = &report.checks[i];
        if (category != 0 && category != check->group + 1) continue;
        ++total;
        if (check->state == '+') ++collected;
        if (check->region != 0) {
            RegionProgress *progress = &heart_progress[check->region];
            ++progress->total;
            if (check->state == '+') ++progress->collected;
            else if (check->state != '-') ++progress->unknown;
        }
    }

    int indexes[MAX_CHECKS];
    int count = visible_checks(indexes);
    enum { LIST_START = 245, LIST_END = 592, ROW_HEIGHT = 43 };
    int top = check_selected;
    if (count > 0) {
        const Check *first = &report.checks[indexes[top]];
        int used = ROW_HEIGHT + heading_height(first, NULL);
        while (top > 0) {
            const Check *above = &report.checks[indexes[top - 1]];
            // The previous first row may share its headings with the row we prepend.
            int extra = ROW_HEIGHT + heading_height(above, NULL) +
                        heading_height(first, above) - heading_height(first, NULL);
            if (used + extra > LIST_END - LIST_START) break;
            used += extra;
            first = above;
            --top;
        }
    }
    int y = LIST_START;
    const Check *previous = NULL;
    for (int i = top; i < count; ++i) {
        const Check *check = &report.checks[indexes[i]];
        if (y + ROW_HEIGHT + heading_height(check, previous) > LIST_END) break;
        if (starts_section(check, previous)) {
            draw_section(check->group, y);
            y += SECTION_HEIGHT;
        }
        if (starts_region(check, previous)) {
            draw_region(check->region, heart_progress[check->region], y);
            y += REGION_HEIGHT;
        }
        if (i == check_selected) box(54, y, 632, 40, selected_color);
        if (!draw_item_art(renderer, art_key(check), 64, y + 2, 36, true))
            icon(category_icon(check->group), 71, y + 10, 21, state_color(check->state));
        text(small_font, check->name, 109, y + 5, 535, ivory, false);
        draw_reward_mark(check->state, 653, y + 10);
        y += ROW_HEIGHT;
        previous = check;
    }
    if (count == 0) {
        text(body_font, tr("Sin checks en este filtro.", "No checks match this filter."), 60, 264, 612, ivory, false);
        text(small_font, tr("Pulsa Y para alternar entre pendientes y todos.",
                           "Press Y to switch between incomplete and all checks."), 60, 311, 612, muted, true);
    }
    char progress[112];
    snprintf(progress, sizeof(progress), tr("%d/%d recolectados    •    %s", "%d/%d collected    •    %s"),
             collected, total, show_all ? tr("Y Ocultar recolectados", "Y Hide collected") : tr("Y Ver todos", "Y Show all"));
    text(small_font, progress, 60, 599, 622, muted, false);

    if (count > 0) {
        const Check *check = &report.checks[indexes[check_selected]];
        if (draw_item_art(renderer, art_key(check), 739, 209, 100, true)) {
            text(small_font, state_name(check->state), 850, 205, 354, state_color(check->state), false);
            text(body_font, check->name, 850, 237, 354, ivory, true);
        } else {
            icon(category_icon(check->group), 742, 201, 25, state_color(check->state));
            text(small_font, state_name(check->state), 780, 200, 432, state_color(check->state), false);
            text(body_font, check->name, 742, 237, 462, ivory, true);
        }
        box(742, 328, 473, 1, selected_color);
        if (spoilers) {
            draw_hint(check, report.notice == NULL ? 596 : 529);
        } else {
            text(small_font, tr("X  Revelar pista", "X  Reveal hint"), 742, 355, 462, muted, false);
        }
    }
    if (report.notice != NULL)
        text(small_font, report.notice, 742, 560, 462, gold, true);
#ifdef __SWITCH__
    footer(tr("L R  Categoría       ↑ ↓  Elegir       X  Pista       Y  Filtro       B  Partidas       +  Salir",
              "L R  Category       ↑ ↓  Select       X  Hint       Y  Filter       B  Saves       +  Quit"));
#else
    footer(tr("← →  Categoría       ↑ ↓  Elegir       X  Pista       Y  Filtro       Esc  Partidas",
              "← →  Category       ↑ ↓  Select       X  Hint       Y  Filter       Esc  Saves"));
#endif
}

static void refresh_saves(void) {
    heading(SAVE_TITLE, tr("Solo lectura", "Read only"));
    text(body_font, tr("Buscando partidas…", "Searching for saves…"), 62, 142, 1120, ivory, false);
    SDL_RenderPresent(renderer);
    saves = root[0] ? scan_saves(root) : (Saves){0};
    memset(previews, 0, sizeof(previews));
    save_selected = 0;
}

#ifdef __SWITCH__
static void manual_path(void) {
    SwkbdConfig keyboard;
    if (R_FAILED(swkbdCreate(&keyboard, 0))) return;
    swkbdConfigMakePresetDefault(&keyboard);
    swkbdConfigSetGuideText(&keyboard, tr("Ruta de la carpeta o del guardado JSON", "Folder or JSON save path"));
    swkbdConfigSetInitialText(&keyboard, root);
    swkbdConfigSetStringLenMax(&keyboard, PATH_SIZE - 7);
    char result[PATH_SIZE] = {0};
    Result outcome = swkbdShow(&keyboard, result, sizeof(result));
    swkbdClose(&keyboard);
    if (R_FAILED(outcome) || result[0] == '\0') return;

    char absolute[PATH_SIZE];
    int length = strncmp(result, "sdmc:/", 6) == 0
        ? snprintf(absolute, sizeof(absolute), "%s", result)
        : snprintf(absolute, sizeof(absolute), "sdmc:/%s", result + (result[0] == '/'));
    if (length < 0 || (size_t)length >= sizeof(absolute)) return;
    while (length > 6 && absolute[length - 1] == '/') absolute[--length] = '\0';
    struct stat info;
    if (stat(absolute, &info) == 0 && S_ISDIR(info.st_mode)) {
        snprintf(root, sizeof(root), "%s", absolute);
        refresh_saves();
    } else {
        open_save(absolute);
    }
}
#else
static void open_windows_path(const char *file) {
    wchar_t windows_path[PATH_SIZE];
    if (!wide_path(file, windows_path, PATH_SIZE)) return;
    DWORD attributes = GetFileAttributesW(windows_path);
    char normalized[PATH_SIZE];
    if (!utf8_path(windows_path, normalized, PATH_SIZE)) return;
    if (attributes != INVALID_FILE_ATTRIBUTES && (attributes & FILE_ATTRIBUTE_DIRECTORY)) {
        snprintf(root, sizeof(root), "%s", normalized);
        viewing = false;
        refresh_saves();
        return;
    }
    char *last = strrchr(normalized, '/');
    if (last != NULL) {
        size_t directory_len = (size_t)(last - normalized);
        if (directory_len == 2 && normalized[1] == ':') ++directory_len;
        snprintf(root, sizeof(root), "%.*s", (int)directory_len, normalized);
        refresh_saves();
        for (size_t i = 0; i < saves.count; ++i) {
            if (strcmp(saves.data[i].path, normalized) == 0) {
                save_selected = (int)i;
                break;
            }
        }
    }
    open_save(normalized);
}

static void manual_path(void) {
    wchar_t file[PATH_SIZE] = {0};
    OPENFILENAMEW dialog = {0};
    dialog.lStructSize = sizeof(dialog);
    dialog.lpstrFilter = english ? L"JSON saves\0*.json\0All files\0*.*\0"
                                 : L"Guardados JSON\0*.json\0Todos los archivos\0*.*\0";
    dialog.lpstrFile = file;
    dialog.nMaxFile = PATH_SIZE;
    dialog.Flags = OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR;
    char picked[PATH_SIZE];
    if (GetOpenFileNameW(&dialog) && utf8_path(file, picked, PATH_SIZE)) open_windows_path(picked);
}
#endif

static void handle_input(unsigned buttons) {
    if (buttons & BTN_LANGUAGE) {
        select_language(!english);
        return;
    }
    if (!viewing) {
        if ((buttons & BTN_UP) && save_selected > 0) --save_selected;
        if ((buttons & BTN_DOWN) && save_selected + 1 < (int)saves.count) ++save_selected;
        if ((buttons & BTN_OPEN) && saves.count > 0) open_save(saves.data[save_selected].path);
        if (buttons & BTN_X) refresh_saves();
        if (buttons & (BTN_Y | BTN_PATH)) manual_path();
        return;
    }

    if (buttons & BTN_BACK) { viewing = false; return; }
    if (report.error != NULL) return;
    int previous_check = check_selected;
    if (buttons & BTN_PREV) category = (category + GROUPS) % (GROUPS + 1);
    if (buttons & BTN_NEXT) category = (category + 1) % (GROUPS + 1);
    if (buttons & BTN_Y) show_all = !show_all;
    if (buttons & BTN_X) spoilers = !spoilers;
    if (buttons & (BTN_PREV | BTN_NEXT | BTN_Y)) check_selected = 0;
    int indexes[MAX_CHECKS];
    int count = visible_checks(indexes);
    if ((buttons & BTN_UP) && check_selected > 0) --check_selected;
    if ((buttons & BTN_DOWN) && check_selected + 1 < count) ++check_selected;
    if (previous_check != check_selected || (buttons & (BTN_PREV | BTN_NEXT | BTN_X | BTN_Y))) {
        hint_scroll = hint_scroll_limit = 0;
    } else if (spoilers && count > 0) {
        if (buttons & BTN_SCROLL_UP) hint_scroll = hint_scroll > 76 ? hint_scroll - 76 : 0;
        if (buttons & BTN_SCROLL_DOWN) {
            hint_scroll += 76;
            if (hint_scroll > hint_scroll_limit) hint_scroll = hint_scroll_limit;
        }
    }
}

#ifdef __SWITCH__
static TTF_Font *open_font(PlFontData *font, int size) {
    return TTF_OpenFontRW(SDL_RWFromConstMem(font->address, (int)font->size), 1, size);
}

int main(int argc, char **argv) {
    PadState pad;
    padConfigureInput(1, HidNpadStyleSet_NpadStandard);
    padInitializeDefault(&pad);
    PlFontData font;
    bool font_service = R_SUCCEEDED(plInitialize(PlServiceType_User));
    bool have_font = font_service && R_SUCCEEDED(plGetSharedFontByType(&font, PlSharedFontType_Standard));
    bool sdl = SDL_Init(SDL_INIT_VIDEO) == 0;
    bool ttf = sdl && TTF_Init() == 0;
    SDL_Window *window = sdl ? SDL_CreateWindow("Termina Tracker", 0, 0, WIDTH, HEIGHT, 0) : NULL;
    if (window != NULL) renderer = SDL_CreateRenderer(window, -1, SDL_RENDERER_ACCELERATED | SDL_RENDERER_PRESENTVSYNC);
    if (window != NULL && renderer == NULL) renderer = SDL_CreateRenderer(window, -1, SDL_RENDERER_SOFTWARE);
    if (have_font && ttf) {
        title_font = open_font(&font, 42);
        body_font = open_font(&font, 28);
        small_font = open_font(&font, 22);
    }
    if (renderer == NULL || title_font == NULL || body_font == NULL || small_font == NULL) {
        if (small_font != NULL) TTF_CloseFont(small_font);
        if (body_font != NULL) TTF_CloseFont(body_font);
        if (title_font != NULL) TTF_CloseFont(title_font);
        if (renderer != NULL) SDL_DestroyRenderer(renderer);
        if (window != NULL) SDL_DestroyWindow(window);
        if (ttf) TTF_Quit();
        if (sdl) SDL_Quit();
        if (font_service) plExit();
        consoleInit(NULL);
        puts("Termina Tracker\nCould not initialize the interface.\nPress + to quit.");
        while (appletMainLoop()) {
            padUpdate(&pad);
            if (padGetButtonsDown(&pad) & HidNpadButton_Plus) break;
            consoleUpdate(NULL);
        }
        consoleExit(NULL);
        return 1;
    }
    SDL_RenderSetLogicalSize(renderer, WIDTH, HEIGHT);
    bool romfs_mounted = R_SUCCEEDED(romfsInit());
    load_art(renderer, argc > 0 ? argv[0] : NULL);
    if (romfs_mounted) romfsExit();
    engine_start();
    refresh_saves();

    bool dirty = true;
    while (appletMainLoop()) {
        SDL_Event event;
        while (SDL_PollEvent(&event)) {
            if (event.type == SDL_WINDOWEVENT) dirty = true;
        }
        padUpdate(&pad);
        u64 buttons = padGetButtonsDown(&pad);
        if (buttons & HidNpadButton_Plus) break;
        if (buttons != 0) {
            unsigned actions = 0;
            if (buttons & HidNpadButton_AnyUp) actions |= BTN_UP;
            if (buttons & HidNpadButton_AnyDown) actions |= BTN_DOWN;
            if (buttons & HidNpadButton_A) actions |= BTN_OPEN;
            if (buttons & HidNpadButton_B) actions |= BTN_BACK;
            if (buttons & HidNpadButton_L) actions |= BTN_PREV;
            if (buttons & HidNpadButton_R) actions |= BTN_NEXT;
            if (buttons & HidNpadButton_X) actions |= BTN_X;
            if (buttons & HidNpadButton_Y) actions |= BTN_Y;
            if (buttons & HidNpadButton_ZL) actions |= BTN_SCROLL_UP;
            if (buttons & HidNpadButton_ZR) actions |= BTN_SCROLL_DOWN;
            if (buttons & HidNpadButton_Minus) actions |= BTN_LANGUAGE;
            handle_input(actions);
            dirty = true;
        }
        if (dirty) {
            if (viewing) draw_report();
            else draw_saves();
            SDL_RenderPresent(renderer);
            dirty = false;
        }
        SDL_Delay(16);
    }

    free(report.parsed);
    engine_stop();
    TTF_CloseFont(small_font);
    TTF_CloseFont(body_font);
    TTF_CloseFont(title_font);
    unload_art();
    SDL_DestroyRenderer(renderer);
    SDL_DestroyWindow(window);
    TTF_Quit();
    SDL_Quit();
    plExit();
    return 0;
}
#else
static unsigned keyboard_actions(SDL_Keycode key) {
    switch (key) {
        case SDLK_UP: return BTN_UP;
        case SDLK_DOWN: return BTN_DOWN;
        case SDLK_RETURN: case SDLK_KP_ENTER: return BTN_OPEN;
        case SDLK_ESCAPE: case SDLK_BACKSPACE: return BTN_BACK;
        case SDLK_LEFT: return BTN_PREV;
        case SDLK_RIGHT: return BTN_NEXT;
        case SDLK_F5: return viewing ? 0 : BTN_X;
        case SDLK_F2: return BTN_LANGUAGE;
        case SDLK_x: return viewing ? BTN_X : 0;
        case SDLK_y: return viewing ? BTN_Y : 0;
        case SDLK_o: return viewing ? 0 : BTN_PATH;
        case SDLK_PAGEUP: return BTN_SCROLL_UP;
        case SDLK_PAGEDOWN: return BTN_SCROLL_DOWN;
        default: return 0;
    }
}

static TTF_Font *open_windows_font(int size) {
    wchar_t windows[PATH_SIZE];
    UINT length = GetWindowsDirectoryW(windows, PATH_SIZE);
    char folder[PATH_SIZE], font[PATH_SIZE];
    if (length == 0 || length >= PATH_SIZE || !utf8_path(windows, folder, PATH_SIZE)) return NULL;
    int written = snprintf(font, sizeof(font), "%s/Fonts/arial.ttf", folder);
    if (written < 0 || (size_t)written >= sizeof(font)) return NULL;
    SDL_RWops *file = SDL_RWFromFile(font, "rb");
    return file == NULL ? NULL : TTF_OpenFontRW(file, 1, size);
}

static void set_window_icon(SDL_Window *window) {
    char *base = SDL_GetBasePath();
    if (base == NULL) return;
    char icon_path[PATH_SIZE];
    int size = snprintf(icon_path, sizeof(icon_path), "%sTerminaTracker.jpg", base);
    SDL_free(base);
    if (size < 0 || (size_t)size >= sizeof(icon_path)) return;
    SDL_Surface *image = IMG_Load(icon_path);
    if (image != NULL) {
        SDL_SetWindowIcon(window, image);
        SDL_FreeSurface(image);
    }
}

int main(void) {
    SDL_SetMainReady();
    if (SDL_Init(SDL_INIT_VIDEO) != 0 || TTF_Init() != 0) {
        MessageBoxW(NULL, L"Could not initialize SDL.", L"Termina Tracker", MB_ICONERROR);
        SDL_Quit();
        return 1;
    }
    SDL_Window *window = SDL_CreateWindow("Termina Tracker", SDL_WINDOWPOS_CENTERED,
                                          SDL_WINDOWPOS_CENTERED, WIDTH, HEIGHT, SDL_WINDOW_RESIZABLE);
    if (window != NULL) renderer = SDL_CreateRenderer(window, -1, SDL_RENDERER_ACCELERATED | SDL_RENDERER_PRESENTVSYNC);
    if (window != NULL && renderer == NULL) renderer = SDL_CreateRenderer(window, -1, SDL_RENDERER_SOFTWARE);
    title_font = open_windows_font(42);
    body_font = open_windows_font(28);
    small_font = open_windows_font(22);
    int result = 0;
    if (renderer == NULL || title_font == NULL || body_font == NULL || small_font == NULL) {
        MessageBoxW(NULL, L"Could not initialize the Termina Tracker interface.", L"Termina Tracker", MB_ICONERROR);
        result = 1;
    } else {
        set_window_icon(window);
        SDL_RenderSetLogicalSize(renderer, WIDTH, HEIGHT);
        load_art(renderer, NULL);
        engine_start();
        int arg_count = 0;
        wchar_t **args = CommandLineToArgvW(GetCommandLineW(), &arg_count);
        char argument[PATH_SIZE];
        if (args != NULL && arg_count > 1 && utf8_path(args[1], argument, PATH_SIZE)) open_windows_path(argument);
        else {
            DWORD attributes = GetFileAttributesW(L"saves");
            if (attributes == INVALID_FILE_ATTRIBUTES || !(attributes & FILE_ATTRIBUTE_DIRECTORY)) root[0] = '\0';
            refresh_saves();
        }
        if (args != NULL) LocalFree(args);
        bool running = true, dirty = true;
        while (running) {
            if (dirty) {
                if (viewing) draw_report();
                else draw_saves();
                SDL_RenderPresent(renderer);
                dirty = false;
            }
            SDL_Event event;
            if (!SDL_WaitEvent(&event)) break;
            if (event.type == SDL_QUIT) running = false;
            if (event.type == SDL_KEYDOWN) {
                if (!viewing && event.key.keysym.sym == SDLK_ESCAPE) running = false;
                else handle_input(keyboard_actions(event.key.keysym.sym));
                dirty = true;
            } else if (event.type == SDL_DROPFILE) {
                open_windows_path(event.drop.file);
                SDL_free(event.drop.file);
                dirty = true;
            } else if (event.type == SDL_MOUSEBUTTONDOWN && event.button.button == SDL_BUTTON_LEFT) {
                SDL_Point point = {event.button.x, event.button.y};
                for (int i = 0; i < 2; ++i) {
                    if (SDL_PointInRect(&point, &language_buttons[i])) {
                        select_language(i == 1);
                        dirty = true;
                        break;
                    }
                }
            } else if (event.type == SDL_WINDOWEVENT) {
                dirty = true;
            }
        }
        free(report.parsed);
        engine_stop();
        unload_art();
    }
    if (small_font != NULL) TTF_CloseFont(small_font);
    if (body_font != NULL) TTF_CloseFont(body_font);
    if (title_font != NULL) TTF_CloseFont(title_font);
    if (renderer != NULL) SDL_DestroyRenderer(renderer);
    if (window != NULL) SDL_DestroyWindow(window);
    TTF_Quit();
    SDL_Quit();
    return result;
}
#endif
