CC ?= clang
AR ?= ar
CFLAGS ?= -std=c11 -Wall -Wextra -Werror -Wno-pedantic  -fPIC -fstack-protector-strong -D_FORTIFY_SOURCE=2 -O2
LEAN_DIR ?= /home/multiplic/.elan/toolchains/leanprover--lean4---v4.32.2
INCLUDES = -I./include -I/home/multiplic/.elan/toolchains/leanprover--lean4---v4.32.2/include

BUILD_DIR = build
LIB_DIR = lib
BIN_DIR = bin

SRCS = src/core/prismndk_enclave.c src/jni/prismndk_jni.c
OBJS = $(patsubst src/%.c,$(BUILD_DIR)/%.o,$(SRCS))

STATIC_LIB = $(LIB_DIR)/libprismndk.a
SHARED_LIB = $(LIB_DIR)/libprismndk.so
TEST_BIN = $(BIN_DIR)/test_prismndk

.PHONY: all clean test directories

all: directories $(STATIC_LIB) $(SHARED_LIB) $(TEST_BIN)

directories:
	@mkdir -p $(BUILD_DIR)/core $(BUILD_DIR)/jni $(LIB_DIR) $(BIN_DIR)

$(BUILD_DIR)/%.o: src/%.c
	@mkdir -p $(dir $@)
	$(CC) $(CFLAGS) $(INCLUDES) -c $< -o $@

$(STATIC_LIB): $(OBJS)
	@mkdir -p $(LIB_DIR)
	ar rcs $@ $^

$(SHARED_LIB): $(OBJS)
	@mkdir -p $(LIB_DIR)
	$(CC) -shared $(CFLAGS) -o $@ $^

$(TEST_BIN): tests/unit/test_prismndk.c $(STATIC_LIB)
	@mkdir -p $(BIN_DIR)
	$(CC) $(CFLAGS) $(INCLUDES) $< -L$(LIB_DIR) -lprismndk -Wl,-rpath,$(abspath $(LIB_DIR)) -o $@

test: $(TEST_BIN)
	@echo "Running PrismNDK Unit Tests..."
	@LD_LIBRARY_PATH=$(abspath $(LIB_DIR)):$$LD_LIBRARY_PATH $(TEST_BIN)

clean:
	rm -rf $(BUILD_DIR) $(LIB_DIR) $(BIN_DIR)
