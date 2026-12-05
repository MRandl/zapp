# Zapp
Zapp is currently a piece of baremetal software that boots on certain ARM64 real and emulated platforms to print a bunch of cute messages.

What it is trying to be is a high-performance operating system kernel, enabling fine-grained control from the userspace on the hardware for maximal flexibility.

Planned features / Santa's wishlist:
- All basic features of an OS: concurrency management, hardware virtualization, filesystems and simple drivers.
- Arbitrary isolated program execution
- A NEW set of syscalls (we are not Linux!)
- Very wishlist-y: A linux syscall compatibility layer to be able to run Linux executables in a best-effort sense


## Build and run
Requires ```rustup>=1.29```, ```cargo>=1.100.1``` and ```qemu-system-aarch64>=10.2.2```. Probably works on a lot of earlier versions of these, but this is not tested.

```make``` will build and run the kernel on QEMU's generic ```virt``` board, with a Cortex A72 CPU by default (```make QEMU_CPU=cortex-a53``` to pick another one).

```make run-rpi4``` will build and run the kernel on an emulated raspberry pi 4b.

## License
Zapp is licensed under AGPLv3.0 or, at your option, higher versions. See the [LICENSE](LICENSE) file.
This repository includes third-party files in the ```third_party/``` folder. They are not part of the zapp project, they are merely redistributed here for your convenience, and each subfolder comes with its own license:
- ```third_party/dtb/```: the Raspberry Pi 4B device tree and its sources, for the sake of facilitating Raspberry Pi-based emulation. See [its license](third_party/dtb/LICENSE).