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

HOST   := $(shell rustc -vV | sed -n 's/^host: //p')

.PHONY: run run-qemu-a72 run-rpi4 build-qemu-a72 build-rpi4 test clean

run: run-$(BOARD)

build-qemu-a72:
	BOARD=qemu-a72 cargo build $(CARGO_FLAGS)
	$(OBJCOPY) -O binary $(OUT)/zapp $(OUT)/zapp.img

build-rpi4:
	BOARD=rpi4 cargo build $(CARGO_FLAGS)
	$(OBJCOPY) -O binary $(OUT)/zapp $(OUT)/kernel8.img

run-qemu-a72: build-qemu-a72
	$(QEMU) -M virt,gic-version=2 -cpu cortex-a72 -nographic \
		-kernel $(OUT)/zapp.img $(QEMU_ARGS)

run-rpi4: build-rpi4
	$(QEMU) -M raspi4b -nographic -no-reboot \
		-kernel $(OUT)/kernel8.img -dtb $(DTB) $(QEMU_ARGS)

test:
	cargo test -p fdt --target $(HOST)

clean:
	cargo clean
