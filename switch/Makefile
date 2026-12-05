include $(DEVKITPRO)/libnx/switch_rules

APP_TITLE := Termina Tracker
APP_AUTHOR := miguelfdz
APP_VERSION := 0.4.3
OUTPUT := dist/TerminaTracker

ARCH := -march=armv8-a+crc+crypto -mtune=cortex-a57 -mtp=soft -fPIE
INCLUDES := -I$(PORTLIBS)/include -I$(LIBNX)/include -Ibuild -Ibuild/wabt
LOCAL_CFLAGS := $(ARCH) -O2 -ffunction-sections -fdata-sections -D__SWITCH__ \
	-DWASM_RT_USE_MMAP=0 -DWASM_RT_MAX_CALL_STACK_DEPTH=4096 $(INCLUDES)
PKG_CONFIG_LIBDIR := $(PORTLIBS)/lib/pkgconfig
PORT_LIBS := $(shell PKG_CONFIG_LIBDIR=$(PKG_CONFIG_LIBDIR) pkg-config --static --libs SDL2_ttf SDL2_image)
LDFLAGS := -specs=$(LIBNX)/switch.specs $(ARCH) -L$(PORTLIBS)/lib -L$(LIBNX)/lib
LD := $(CC)
LIBS := $(PORT_LIBS) -lnx -lm
NROFLAGS := --nacp=$(OUTPUT).nacp
APP_ICON := assets/TerminaTracker.jpg
APP_ART := assets/public-art
ART_FILES := $(addprefix $(APP_ART)/,background.png item-icons.png reward-icons.png rupee.png)
NROFLAGS += --icon=$(APP_ICON) --romfsdir=$(APP_ART)
RUNTIME := wasm-rt-impl wasm-rt-mem-impl wasm-rt-exceptions-impl
OFILES := build/main.o build/art.o build/storage.o build/tracker.o $(addprefix build/,$(addsuffix .o,$(RUNTIME)))

.PHONY: all force-package
all: $(OUTPUT).nro

$(OUTPUT).nro: $(OUTPUT).elf $(OUTPUT).nacp $(APP_ICON) $(ART_FILES) force-package

force-package:

$(OUTPUT).elf: $(OFILES) | dist

$(OUTPUT).nacp: | dist

dist:
	mkdir -p $@

build/%.o: native/%.c native/storage.h native/art.h build/tracker.h Makefile
	$(CC) $(LOCAL_CFLAGS) -Wall -Wextra -Werror -c $< -o $@

build/tracker.o: build/tracker.c build/tracker.h Makefile
	$(CC) $(LOCAL_CFLAGS) -c $< -o $@

build/wasm-rt-%.o: build/wabt/wasm-rt-%.c Makefile
	$(CC) $(LOCAL_CFLAGS) -c $< -o $@
