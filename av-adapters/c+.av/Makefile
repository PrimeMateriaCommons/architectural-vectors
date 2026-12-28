CC ?= clang
AR ?= ar
CFLAGS ?= -std=c11 -Wall -Wextra -Werror -Wno-pedantic  -fPIC -fstack-protector-strong -D_FORTIFY_SOURCE=2 -O2
LEAN_DIR ?= /home/multiplic/.elan/toolchains/leanprover--lean4---v4.32.2
INCLUDES = -I./include -I/home/multiplic/.elan/toolchains/leanprover--lean4---v4.32.2/include
LEAN_LIBS = -L$(LEAN_DIR)/lib/lean -lleanshared

BUILD_DIR = build
LIB_DIR = lib
BIN_DIR = bin

SRCS_CORE = src/core/prismc_error.c src/core/prismc_arena.c src/core/prismc_runtime.c
SRCS_FFI = src/ffi/prismc_lean.c src/ffi/prismc_rust.c
ALL_SRCS = $(SRCS_CORE) $(SRCS_FFI)
OBJS = $(patsubst src/%.c,$(BUILD_DIR)/%.o,$(ALL_SRCS))

STATIC_LIB = $(LIB_DIR)/libprismc.a
SHARED_LIB = $(LIB_DIR)/libprismc.so
TEST_BIN = $(BIN_DIR)/test_prismc

.PHONY: all clean test directories

all: directories $(STATIC_LIB) $(SHARED_LIB) $(TEST_BIN)

directories:
	@mkdir -p $(BUILD_DIR)/core $(BUILD_DIR)/ffi $(LIB_DIR) $(BIN_DIR)

$(BUILD_DIR)/%.o: src/%.c
	@mkdir -p $(dir $@)
	$(CC) $(CFLAGS) $(INCLUDES) -c $< -o $@

$(STATIC_LIB): $(OBJS)
	@mkdir -p $(LIB_DIR)
	ar rcs $@ $^

$(SHARED_LIB): $(OBJS)
	@mkdir -p $(LIB_DIR)
	$(CC) -shared $(CFLAGS) -o $@ $^ $(LEAN_LIBS) -Wl,-rpath,$(LEAN_DIR)/lib/lean

$(TEST_BIN): tests/unit/test_prismc.c $(STATIC_LIB)
	@mkdir -p $(BIN_DIR)
	$(CC) $(CFLAGS) $(INCLUDES) $< -L$(LIB_DIR) -lprismc $(LEAN_LIBS) -Wl,-rpath,$(abspath $(LIB_DIR)) -Wl,-rpath,$(LEAN_DIR)/lib/lean -o $@

test: $(TEST_BIN)
	@echo "Running PrismC Unit Tests..."
	@LD_LIBRARY_PATH=$(abspath $(LIB_DIR)):$(LEAN_DIR)/lib/lean:$$LD_LIBRARY_PATH $(TEST_BIN)

clean:
	rm -rf $(BUILD_DIR) $(LIB_DIR) $(BIN_DIR)
