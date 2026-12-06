BOARD     ?= qemu-virt
PROFILE   ?= debug
QEMU_ARGS ?=
QEMU_CPU  ?= cortex-a72

BOARDS := qemu-virt rpi4
TARGET := aarch64-unknown-none-softfloat
DTB    := third_party/dtb/bcm2711-rpi-4-b.dtb
QEMU   := qemu-system-aarch64
HOST   := $(shell rustc -vV | sed -n 's/^host: //p')

CARGO_FLAGS := --no-default-features $(if $(filter release,$(PROFILE)),--release)
OBJCOPY ?= $(or $(shell command -v rust-objcopy 2>/dev/null),\
	$(shell rustc --print sysroot)/lib/rustlib/$(HOST)/bin/llvm-objcopy)

out = target/$(1)/$(TARGET)/$(PROFILE)
IMG_qemu-virt := zapp.img
IMG_rpi4     := kernel8.img

.PHONY: run build check test clean $(addprefix build-,$(BOARDS)) $(addprefix run-,$(BOARDS)) \
	$(addprefix check-,$(BOARDS))

run: run-$(BOARD)
build: build-$(BOARD)
check: $(addprefix check-,$(BOARDS)) test

$(addprefix check-,$(BOARDS)): check-%:
	cargo clippy $(CARGO_FLAGS) --features board-$* --target-dir target/$* -- -D warnings

$(addprefix build-,$(BOARDS)): build-%:
	cargo build $(CARGO_FLAGS) --features board-$* --target-dir target/$*
	$(OBJCOPY) -O binary $(call out,$*)/zapp $(call out,$*)/$(IMG_$*)

run-qemu-virt: build-qemu-virt
	$(QEMU) -M virt,gic-version=2 -cpu $(QEMU_CPU) -nographic \
		-kernel $(call out,qemu-virt)/$(IMG_qemu-virt) $(QEMU_ARGS)

run-rpi4: build-rpi4
	$(QEMU) -M raspi4b -nographic -no-reboot \
		-kernel $(call out,rpi4)/$(IMG_rpi4) -dtb $(DTB) $(QEMU_ARGS)

TEST_DTBS := crates/fdt/testdata/qemu-virt.dtb

test: $(TEST_DTBS)
	cargo test -p fdt --target $(HOST)

crates/fdt/testdata/%.dtb: crates/fdt/testdata/%.dts
	dtc -I dts -O dtb -o $@ $<

clean:
	cargo clean
