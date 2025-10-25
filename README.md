# illumos-fb

The **illumos-fb** crate provides access to the system framebuffer using the
[fbio(4I)](https://illumos.org/man/4I/fbio) interface.  This facility allows a
user process to obtain a writeable mapping, determine the screen dimensions and
pixel layout, and stop the kernel from continuing to draw the text console
while the program is running.

## Licence

Unless otherwise noted, all components are dual-licenced under either the [MIT
Licence](./LICENSE-MIT) or the [Apache License Version 2.0](./LICENSE-APACHE).
