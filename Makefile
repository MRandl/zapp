# Build zapp and boot it in QEMU.
#
#   make                         # = make run, QEMU virt (cortex-a72), debug build
#   make run BOARD=rpi4          # QEMU raspi4b (or: make run-rpi4)
#   make run-rpi4 PROFILE=release
#   make run-qemu-a72 QEMU_ARGS="-s -S"   # extra QEMU args (here: wait for gdb)

BOARD     ?= qemu-a72
PROFILE   ?= debug
QEMU_ARGS ?=

TARGET := aarch64-unknown-none-softfloat
OUT    := target/$(TARGET)/$(PROFILE)
DTB    := dtb/bcm2711-rpi-4-b.dtb
QEMU   := qemu-system-aarch64

CARGO_FLAGS := $(if $(filter release,$(PROFILE)),--release)
OBJCOPY ?= $(or $(shell command -v rust-objcopy 2>/dev/null),\
	$(shell rustc --print sysroot)/lib/rustlib/x86_64-unknown-linux-gnu/bin/llvm-objcopy)

# cargo does its own change tracking, so the build targets are always phony.
.PHONY: run run-qemu-a72 run-rpi4 build-qemu-a72 build-rpi4 clean

run: run-$(BOARD)

build-qemu-a72:
	BOARD=qemu-a72 cargo build $(CARGO_FLAGS)

build-rpi4:
	BOARD=rpi4 cargo build $(CARGO_FLAGS)
	$(OBJCOPY) -O binary $(OUT)/zapp $(OUT)/kernel8.img

# ELF boot: QEMU loads segments at their link address, x0 = 0, and puts the
# DTB at the base of RAM (it fits below KERNEL_LOAD_ADDR).
run-qemu-a72: build-qemu-a72
	$(QEMU) -M virt,gic-version=2 -cpu cortex-a72 -nographic \
		-kernel $(OUT)/zapp $(QEMU_ARGS)

# Raw image: QEMU uses the Linux boot protocol, loads it at 0x80000 and passes
# the DTB pointer in x0, like the real Pi firmware.
# -no-reboot: the watchdog shutdown is a plain reset under QEMU (no halt
# partition), so exit instead of boot-looping.
run-rpi4: build-rpi4
	$(QEMU) -M raspi4b -nographic -no-reboot \
		-kernel $(OUT)/kernel8.img -dtb $(DTB) $(QEMU_ARGS)

clean:
	cargo clean
	rm -f kernel8.img
