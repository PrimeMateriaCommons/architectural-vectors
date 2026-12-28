#!/usr/bin/env bash
# Sourceable environment for PrismC native toolchain under PrismΞX
set -a

# PrismΞX Toolchain Environment
source /home/citizen/Projects/PrismΛV/rustc/env.sh

# Compiler and Linker configuration
export PRISMC_ROOT="/home/citizen/Projects/PrismΛV/library/PrismC"
export PRISMX_LLVM_BIN="/home/citizen/Projects/PrismΛV/library/PrismΞX/PrismΞX/build/x86_64-unknown-linux-gnu/ci-llvm/bin"
export CC="${CC:-clang}"
export AR="${PRISMX_LLVM_BIN}/llvm-ar"
export NM="${PRISMX_LLVM_BIN}/llvm-nm"
export OBJCOPY="${PRISMX_LLVM_BIN}/llvm-objcopy"
export OBJDUMP="${PRISMX_LLVM_BIN}/llvm-objdump"
export STRIP="${PRISMX_LLVM_BIN}/llvm-strip"
export LLD="${PRISMX_LLVM_BIN}/lld"

# Lean 4 SDK Include and Library Paths
export LEAN_DIR="/home/citizen/.elan/toolchains/leanprover--lean4---v4.32.1"
export LD_LIBRARY_PATH="${PRISMC_ROOT}/lib:${LEAN_DIR}/lib/lean:${LD_LIBRARY_PATH}"

echo "✅ PrismC environment loaded with PrismΞX LLVM and Lean 4."
set +a
