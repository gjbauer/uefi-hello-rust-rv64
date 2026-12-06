# uefi-hello-rust-rv64
A "Hello, World!" Rust UEFI application for RISC-V 64

### In order to build the UEFI application, GenFw from EDK II base tools must be installed

Either build the base tools yourself from source, or use [my tap](https://github.com/gjbauer/homebrew-edk2) to install through Homebrew

To build, add the proper Rust target using`rustup
rustup target add riscv64gc-unknown-none-elf`
Then build the ELF binary
`cargo build --release 
Finally, convert the ELF binary to a COFF application
`GenFw \ `
`    -e UEFI_APPLICATION \`
`    -o BOOTRISCV64.EFI \`
    target/riscv64gc-unknown-none-elf/release/oxide-loader
