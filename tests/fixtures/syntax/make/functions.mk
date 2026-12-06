# Build settings for the zork tool
PREFIX ?= /usr/local
SOURCES := $(wildcard src/*.c)
OBJECTS = $(patsubst src/%.c,build/%.o,$(SOURCES))
export CFLAGS += -Wall -O2
override LDLIBS := -lm

ifdef DEBUG
CFLAGS += -g
else ifeq ($(MODE),fast)
CFLAGS += -O3
endif

define compile_one
build/$(1).o: src/$(1).c
	$$(CC) $$(CFLAGS) -c $$< -o $$@
endef

NAMES := $(foreach name,$(SOURCES),$(notdir $(basename $(name))))
$(foreach unit,$(NAMES),$(eval $(call compile_one,$(unit))))

.PHONY: all clean
all: zork

zork: $(OBJECTS)
	$(CC) $(LDFLAGS) -o $@ $^ $(LDLIBS)

# remove what the build left behind
clean:
	rm -rf build zork
	@echo "cleaned $(words $(OBJECTS)) files"

include $(wildcard deps/*.d)
-include local.mk
