BOARD     ?= qemu-a72
PROFILE   ?= debug
QEMU_ARGS ?=

BOARDS := qemu-a72 rpi4
TARGET := aarch64-unknown-none-softfloat
DTB    := dtb/bcm2711-rpi-4-b.dtb
QEMU   := qemu-system-aarch64
HOST   := $(shell rustc -vV | sed -n 's/^host: //p')

CARGO_FLAGS := --no-default-features $(if $(filter release,$(PROFILE)),--release)
OBJCOPY ?= $(or $(shell command -v rust-objcopy 2>/dev/null),\
	$(shell rustc --print sysroot)/lib/rustlib/$(HOST)/bin/llvm-objcopy)

out = target/$(1)/$(TARGET)/$(PROFILE)
IMG_qemu-a72 := zapp.img
IMG_rpi4     := kernel8.img

.PHONY: run build test clean $(addprefix build-,$(BOARDS)) $(addprefix run-,$(BOARDS))

run: run-$(BOARD)
build: build-$(BOARD)

$(addprefix build-,$(BOARDS)): build-%:
	cargo build $(CARGO_FLAGS) --features board-$* --target-dir target/$*
	$(OBJCOPY) -O binary $(call out,$*)/zapp $(call out,$*)/$(IMG_$*)

run-qemu-a72: build-qemu-a72
	$(QEMU) -M virt,gic-version=2 -cpu cortex-a72 -nographic \
		-kernel $(call out,qemu-a72)/$(IMG_qemu-a72) $(QEMU_ARGS)

run-rpi4: build-rpi4
	$(QEMU) -M raspi4b -nographic -no-reboot \
		-kernel $(call out,rpi4)/$(IMG_rpi4) -dtb $(DTB) $(QEMU_ARGS)

test:
	cargo test -p fdt --target $(HOST)

clean:
	cargo clean
