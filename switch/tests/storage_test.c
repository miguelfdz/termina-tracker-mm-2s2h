#include "storage.h"
#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

int main(int argc, char **argv) {
    assert(argc == 2);
    assert(engine_start());

    Saves saves = scan_saves(argv[1]);
    assert(!saves.truncated);
    assert(saves.count == 5);
    assert(strstr(saves.data[0].path, "/2ship/saves/file1.json") != NULL);
    assert(saves.data[0].slot == 1 && !saves.data[0].backup);
    assert(saves.data[1].slot == 1 && saves.data[1].backup);
    assert(saves.data[2].slot == 2 && !saves.data[2].backup);
    assert(saves.data[3].slot == 4);
    assert(strstr(saves.data[4].path, "/renamed/config/saves/file3.json") != NULL);
    assert(saves.data[4].slot == 3);

    const char *error = NULL;
    char *report = get_report(saves.data[0].path, &error, false);
    assert(report != NULL);
    assert(strstr(report, "REPORT\tNuevo ciclo\tVida verificada\t44\t4") != NULL);
    assert(strstr(report, "\tDía 1\t18\t0\t") != NULL);
    assert(strstr(report, "\t44/52\t24/24\t6/6\t++++\t++++\n") != NULL);
    assert(strstr(report, "\tTumba del Cementerio de Ikana\t") != NULL);
    assert(strstr(report, "segunda noche") != NULL);
    assert(strstr(report, "\tbeneath-the-graveyard-piece-of-heart\tSegunda noche,") != NULL);
    assert(strstr(report, "\tcaptains-hat,lens-icon,bomb-icon\t+Sombrero del Capitán|") != NULL);
    assert(strstr(report, "\tbunny-hood\tBremen Mask") != NULL);
    assert(strstr(report, "\tdampes-bottle\t") != NULL);
    assert(strstr(report, "\tstone-tower-temple-inverted-boss-heart-container\t") != NULL);
    free(report);

    report = get_report(saves.data[0].path, &error, true);
    assert(report != NULL);
    assert(strstr(report, "REPORT\tNew cycle\tHealth verified\t44\t4") != NULL);
    assert(strstr(report, "\tDay 1\t18\t0\t") != NULL);
    assert(strstr(report, "\tBeneath The Graveyard Piece Of Heart\t") != NULL);
    assert(strstr(report, "\t+Captain's Hat|?Second night|") != NULL);
    free(report);

    report = get_report(saves.data[2].path, &error, false);
    assert(report != NULL);
    assert(strstr(report, "REPORT\tBúho\tVida verificada\t33\t4") != NULL);
    assert(strstr(report, "\tDía 1\t15\t1\t") != NULL);
    free(report);

    for (int i = 3; i < 5; ++i) {
        report = get_report(saves.data[i].path, &error, false);
        assert(report != NULL);
        assert(strncmp(report, "ERROR\t", 6) == 0);
        free(report);
    }

    assert(get_report("/missing/file1.json", &error, false) == NULL);
    assert(error != NULL);
    engine_stop();
    puts("Search, file slots, backups, version errors and Rust reports passed.");
}
