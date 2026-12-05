#ifndef TERMINA_ART_H
#define TERMINA_ART_H
#include <SDL2/SDL.h>
#include <stdbool.h>

bool load_art(SDL_Renderer *renderer, const char *executable);
void unload_art(void);
bool draw_rupee_art(SDL_Renderer *renderer, SDL_Rect destination);
bool draw_hint_image(SDL_Renderer *renderer, const char *id, SDL_Rect bounds);
bool draw_item_art(SDL_Renderer *renderer, const char *key, int x, int y, int size, bool active);
bool draw_tinted_item_art(SDL_Renderer *renderer, const char *key, int x, int y, int size, SDL_Color tint);
void draw_atmosphere(SDL_Renderer *renderer, int width, int height);
void draw_panel(SDL_Renderer *renderer, SDL_Rect bounds, SDL_Color face, int radius);
#endif
