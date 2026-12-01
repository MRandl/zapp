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

.PHONY: run run-qemu-a72 run-rpi4 build-qemu-a72 build-rpi4 clean

run: run-$(BOARD)

build-qemu-a72:
	BOARD=qemu-a72 cargo build $(CARGO_FLAGS)

build-rpi4:
	BOARD=rpi4 cargo build $(CARGO_FLAGS)
	$(OBJCOPY) -O binary $(OUT)/zapp $(OUT)/kernel8.img

run-qemu-a72: build-qemu-a72
	$(QEMU) -M virt,gic-version=2 -cpu cortex-a72 -nographic \
		-kernel $(OUT)/zapp $(QEMU_ARGS)

run-rpi4: build-rpi4
	$(QEMU) -M raspi4b -nographic -no-reboot \
		-kernel $(OUT)/kernel8.img -dtb $(DTB) $(QEMU_ARGS)

clean:
	cargo clean
