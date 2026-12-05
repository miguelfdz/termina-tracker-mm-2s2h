#include "art.h"
#include <SDL2/SDL_image.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

enum { SHEET_WIDTH = 252, CELL = 42, LEGACY_SHEET_HEIGHT = 1722,
       SHEET_HEIGHT = LEGACY_SHEET_HEIGHT + CELL, REWARD_CELL = 64, REWARD_COLUMNS = 5 };
#ifndef _WIN32
static const char *default_art_folder = "sdmc:/switch/TerminaTracker";
#endif
static SDL_Texture *sheet, *reward_sheet, *rupee, *background, *hint_image;
static bool has_dampe_tile;
static const char *app_executable;
static char hint_id[128];

// Coordinates into the bundled or locally overridden item atlas.
typedef struct { const char *id; int x, y; } Sprite;

static const char *reward_icons[] = {
    "song-of-time", "song-of-healing", "eponas-song", "song-of-soaring", "song-of-storms",
    "sonata-of-awakening", "goron-lullaby", "new-wave-bossa-nova", "elegy-of-emptiness", "oath-to-order",
    "great-bay-fairy-defense", "woodfall-fairy-spin", "clock-town-fairy-magic", "snowhead-fairy-magic"
};

#define MASK(id, column, row) {id, (column) * CELL, 756 + (row) * CELL}
#define BOTTLE(id, column, row) {id, (column) * CELL, 336 + (row) * CELL}
#define BOSS(id, column) {id, (column) * CELL, 1302}
static const Sprite sprites[] = {
    {"heart-piece-icon", 126, 1344},
    {"heart-container-icon", 84, 1344},
    {"stray-fairy-icon", 126, 1470},
    {"ocarina-icon", 0, 126},
    {"woodfall-bow", 42, 126},
    {"gilded-sword", 84, 1008},
    {"mirror-shield", 210, 1008},
    {"quiver-icon", 168, 1134},
    {"bomb-bag-20", 0, 1134},
    {"bomb-bag-30", 42, 1134},
    {"bomb-bag-40", 84, 1134},
    {"bank-wallet", 0, 1176},
    {"ocean-spider-house-wallet", 42, 1176},
    {"ikana-fairy-sword", 168, 210},
    {"lens-icon", 84, 210},
    {"hookshot-icon", 126, 210},
    {"pictograph-icon", 42, 210},
    {"powder-keg-icon", 0, 210},
    {"bomb-icon", 0, 168},
    {"bombchu-icon", 42, 168},
    {"beans-icon", 168, 168},
    {"moons-tear-icon", 0, 588},
    {"skull-token-icon", 42, 1344},
    {"razor-sword-icon", 42, 1008},
    MASK("postmans-hat", 0, 0),
    MASK("all-night-mask", 1, 0),
    MASK("blast-mask", 2, 0),
    MASK("stone-mask", 3, 0),
    MASK("great-fairys-mask", 4, 0),
    MASK("deku-mask", 5, 0),
    MASK("keaton-mask", 0, 1),
    MASK("bremen-mask", 1, 1),
    MASK("bunny-hood", 2, 1),
    MASK("don-geros-mask", 3, 1),
    MASK("mask-of-scents", 4, 1),
    MASK("goron-mask", 5, 1),
    MASK("romanis-mask", 0, 2),
    MASK("circus-leaders-mask", 1, 2),
    MASK("kafeis-mask", 2, 2),
    MASK("couples-mask", 3, 2),
    MASK("mask-of-truth", 4, 2),
    MASK("zora-mask", 5, 2),
    MASK("kamaros-mask", 0, 3),
    MASK("gibdo-mask", 1, 3),
    MASK("garos-mask", 2, 3),
    MASK("captains-hat", 3, 3),
    MASK("giants-mask", 4, 3),
    MASK("fierce-deitys-mask", 5, 3),
    BOTTLE("kotakes-bottle", 1, 0),
    BOTTLE("romanis-bottle", 0, 1),
    BOTTLE("beaver-race-bottle", 0, 0),
    BOTTLE("goron-race-bottle", 3, 2),
    BOTTLE("madame-aromas-bottle", 0, 3),
    BOTTLE("dampes-bottle", 0, 0),
    BOSS("woodfall-temple-boss-container", 0),
    BOSS("snowhead-temple-boss-heart-container", 1),
    BOSS("great-bay-temple-boss-heart-container", 2),
    BOSS("stone-tower-temple-inverted-boss-heart-container", 3),
};
#undef MASK
#undef BOTTLE
#undef BOSS

static uint32_t be32(const Uint8 *bytes) {
    return ((uint32_t)bytes[0] << 24) | ((uint32_t)bytes[1] << 16)
        | ((uint32_t)bytes[2] << 8) | bytes[3];
}

static SDL_Texture *load_png(SDL_Renderer *renderer, const char *path, int width, int height) {
    SDL_RWops *file = SDL_RWFromFile(path, "rb");
    if (file == NULL) return NULL;
    Uint8 header[24];
    bool valid = SDL_RWread(file, header, 1, sizeof(header)) == sizeof(header)
        && memcmp(header, "\x89PNG\r\n\x1A\n", 8) == 0
        && memcmp(header + 12, "IHDR", 4) == 0;
    if (valid) {
        uint32_t w = be32(header + 16), h = be32(header + 20);
        valid = w > 0 && w <= 2048 && h > 0 && h <= 2048
            && (width == 0 || w == (uint32_t)width)
            && (height == 0 || h == (uint32_t)height
                || (height == SHEET_HEIGHT && h == LEGACY_SHEET_HEIGHT))
            && SDL_RWseek(file, 0, RW_SEEK_SET) == 0;
    }
    SDL_Surface *surface = valid ? IMG_LoadPNG_RW(file) : NULL;
    SDL_RWclose(file);
    if (surface == NULL) return NULL;
    SDL_Texture *texture = NULL;
    if (surface->w == (int)be32(header + 16) && surface->h == (int)be32(header + 20))
        texture = SDL_CreateTextureFromSurface(renderer, surface);
    SDL_FreeSurface(surface);
    if (texture != NULL) SDL_SetTextureScaleMode(texture, SDL_ScaleModeLinear);
    return texture;
}

static SDL_Texture *load_local_png(SDL_Renderer *renderer, const char *executable,
                                    const char *name, int width, int height) {
    char path[512];
#ifdef _WIN32
    (void)executable;
    char *directory = SDL_GetBasePath();
    if (directory == NULL) return NULL;
    int length = snprintf(path, sizeof(path), "%s%s", directory, name);
    SDL_free(directory);
    return length >= 0 && (size_t)length < sizeof(path) ? load_png(renderer, path, width, height) : NULL;
#else
    if (executable != NULL && strncmp(executable, "sdmc:/", 6) == 0) {
        const char *slash = strrchr(executable, '/');
        int length = snprintf(path, sizeof(path), "%.*s/%s", (int)(slash - executable), executable, name);
        if (length >= 0 && (size_t)length < sizeof(path)) {
            SDL_Texture *texture = load_png(renderer, path, width, height);
            if (texture != NULL) return texture;
        }
    }
    snprintf(path, sizeof(path), "%s/%s", default_art_folder, name);
    return load_png(renderer, path, width, height);
#endif
}

static SDL_Texture *load_app_png(SDL_Renderer *renderer, const char *executable,
                                 const char *name, int width, int height) {
    // A local art pack can override the original artwork shipped with the app.
    char optional[64];
    snprintf(optional, sizeof(optional), "art/%s", name);
    SDL_Texture *texture = load_local_png(renderer, executable, optional, width, height);
    if (texture != NULL) return texture;

    char embedded[64];
    snprintf(embedded, sizeof(embedded), "romfs:/%s", name);
    texture = load_png(renderer, embedded, width, height);
    return texture != NULL ? texture : load_local_png(renderer, executable, name, width, height);
}

bool load_art(SDL_Renderer *renderer, const char *executable) {
    unload_art();
    app_executable = executable;
    sheet = load_app_png(renderer, executable, "item-icons.png", SHEET_WIDTH, SHEET_HEIGHT);
    int sheet_height;
    has_dampe_tile = sheet != NULL && SDL_QueryTexture(sheet, NULL, NULL, NULL, &sheet_height) == 0
        && sheet_height == SHEET_HEIGHT;
    reward_sheet = load_app_png(renderer, executable, "reward-icons.png", REWARD_COLUMNS * REWARD_CELL, 3 * REWARD_CELL);
    if (reward_sheet != NULL) SDL_SetTextureScaleMode(reward_sheet, SDL_ScaleModeNearest);
    rupee = load_app_png(renderer, executable, "rupee.png", 341, 341);
    if (rupee != NULL) SDL_SetTextureScaleMode(rupee, SDL_ScaleModeNearest);
    background = load_app_png(renderer, executable, "background.png", 0, 0);
    return sheet != NULL;
}

void unload_art(void) {
    if (sheet != NULL) SDL_DestroyTexture(sheet);
    if (reward_sheet != NULL) SDL_DestroyTexture(reward_sheet);
    if (rupee != NULL) SDL_DestroyTexture(rupee);
    if (background != NULL) SDL_DestroyTexture(background);
    if (hint_image != NULL) SDL_DestroyTexture(hint_image);
    sheet = NULL;
    reward_sheet = NULL;
    rupee = NULL;
    background = NULL;
    hint_image = NULL;
    hint_id[0] = '\0';
    app_executable = NULL;
}

bool draw_rupee_art(SDL_Renderer *renderer, SDL_Rect destination) {
    if (rupee == NULL) return false;
    // Skip the transparent margins of the supplied 341 × 341 PNG.
    const SDL_Rect source = {99, 37, 143, 262};
    return SDL_RenderCopy(renderer, rupee, &source, &destination) == 0;
}

bool draw_tinted_item_art(SDL_Renderer *renderer, const char *key, int x, int y, int size, SDL_Color tint) {
    if (key == NULL) return false;
    SDL_Rect destination = {x, y, size, size};
    if (reward_sheet != NULL) {
        for (size_t i = 0; i < sizeof(reward_icons) / sizeof(reward_icons[0]); ++i) {
            if (strcmp(key, reward_icons[i]) != 0) continue;
            SDL_Rect source = {(int)(i % REWARD_COLUMNS) * REWARD_CELL,
                               (int)(i / REWARD_COLUMNS) * REWARD_CELL, REWARD_CELL, REWARD_CELL};
            SDL_SetTextureColorMod(reward_sheet, tint.r, tint.g, tint.b);
            return SDL_RenderCopy(renderer, reward_sheet, &source, &destination) == 0;
        }
    }
    if (sheet == NULL) return false;
    for (size_t i = 0; i < sizeof(sprites) / sizeof(sprites[0]); ++i) {
        if (strcmp(key, sprites[i].id) != 0) continue;
        SDL_Rect source = {sprites[i].x, sprites[i].y, CELL, CELL};
        if (has_dampe_tile && strcmp(key, "dampes-bottle") == 0) source.y = LEGACY_SHEET_HEIGHT;
        SDL_SetTextureColorMod(sheet, tint.r, tint.g, tint.b);
        return SDL_RenderCopy(renderer, sheet, &source, &destination) == 0;
    }
    return false;
}

bool draw_item_art(SDL_Renderer *renderer, const char *key, int x, int y, int size, bool active) {
    Uint8 shade = active ? 255 : 0;
    return draw_tinted_item_art(renderer, key, x, y, size, (SDL_Color){shade, shade, shade, 255});
}

bool draw_hint_image(SDL_Renderer *renderer, const char *id, SDL_Rect bounds) {
    size_t length = strlen(id);
    if (bounds.w <= 0 || bounds.h <= 0 || length == 0 || length >= sizeof(hint_id)
        || strspn(id, "abcdefghijklmnopqrstuvwxyz0123456789-") != length) return false;
    if (strcmp(hint_id, id) != 0) {
        char name[sizeof(hint_id) + sizeof("hints/.png")];
        snprintf(name, sizeof(name), "hints/%s.png", id);
        if (hint_image != NULL) SDL_DestroyTexture(hint_image);
        hint_image = load_local_png(renderer, app_executable, name, 0, 0);
        memcpy(hint_id, id, length + 1);
    }
    int w, h;
    if (hint_image == NULL || SDL_QueryTexture(hint_image, NULL, NULL, &w, &h) != 0) return false;
    if (bounds.w * h > bounds.h * w) bounds.w = bounds.h * w / h;
    else bounds.h = bounds.w * h / w;
    return SDL_RenderCopy(renderer, hint_image, NULL, &bounds) == 0;
}

static void fill(SDL_Renderer *renderer, SDL_Rect rect, SDL_Color c) {
    SDL_SetRenderDrawColor(renderer, c.r, c.g, c.b, c.a);
    SDL_RenderFillRect(renderer, &rect);
}

void draw_atmosphere(SDL_Renderer *renderer, int width, int height) {
    int w, h;
    if (background != NULL && SDL_QueryTexture(background, NULL, NULL, &w, &h) == 0) {
        SDL_Rect crop = {0, 0, w, h};
        if (w * height > h * width) {
            crop.w = h * width / height;
            crop.x = (w - crop.w) / 2;
        } else {
            crop.h = w * height / width;
            crop.y = (h - crop.h) * 2 / 3;
        }
        SDL_Rect frame = {0, 0, width, height};
        if (SDL_RenderCopy(renderer, background, &crop, &frame) == 0) {
            SDL_SetRenderDrawBlendMode(renderer, SDL_BLENDMODE_BLEND);
            fill(renderer, frame, (SDL_Color){13, 17, 37, 100});
            SDL_SetRenderDrawBlendMode(renderer, SDL_BLENDMODE_NONE);
            return;
        }
    }
    for (int y = 0; y < height; y += 3) {
        const uint32_t shade = (uint32_t)(y * 256 / height);
        fill(renderer, (SDL_Rect){0,y,width,3}, (SDL_Color){15 + shade/12, 19 + shade/16, 38 + shade/11, 255});
    }
    SDL_SetRenderDrawBlendMode(renderer, SDL_BLENDMODE_BLEND);

    const SDL_Vertex haze[] = {
        {{0,height},{48,38,88,140},{0,0}}, {{0,height/2},{27,66,110,64},{0,0}},
        {{width,height/6},{49,77,121,0},{0,0}}, {{width,height},{27,50,82,92},{0,0}}
    };
    const int triangles[] = {0,1,2,0,2,3};
    SDL_RenderGeometry(renderer, NULL, haze, 4, triangles, 6);
    SDL_SetRenderDrawBlendMode(renderer, SDL_BLENDMODE_NONE);
}

static void fill_rounded(SDL_Renderer *renderer, SDL_Rect bounds, SDL_Color color, int radius) {
    fill(renderer, (SDL_Rect){bounds.x, bounds.y + radius, bounds.w, bounds.h - 2 * radius}, color);
    int inset = radius;
    for (int row = 0; row < radius; ++row) {
        int dy = radius - row - 1;
        while (inset > 0 && (radius - inset + 1) * (radius - inset + 1) + dy * dy <= radius * radius)
            --inset;
        int left = bounds.x + inset;
        int right = bounds.x + bounds.w - inset - 1;
        SDL_RenderDrawLine(renderer, left, bounds.y + row, right, bounds.y + row);
        int bottom = bounds.y + bounds.h - row - 1;
        SDL_RenderDrawLine(renderer, left, bottom, right, bottom);
    }
}

void draw_panel(SDL_Renderer *renderer, SDL_Rect bounds, SDL_Color face, int radius) {
    SDL_SetRenderDrawBlendMode(renderer, SDL_BLENDMODE_BLEND);
    fill_rounded(renderer, bounds, (SDL_Color){102, 120, 166, 87}, radius);
    face.a = background != NULL ? 174 : 242;
    SDL_Rect inner = {bounds.x + 1, bounds.y + 1, bounds.w - 2, bounds.h - 2};
    fill_rounded(renderer, inner, face, radius - 1);
    SDL_SetRenderDrawBlendMode(renderer, SDL_BLENDMODE_NONE);
}
