# Rust code for RISC-V CPU

## Build

```
$ cargo install cargo-make
$ cargo install cargo-binutils
$ rustup target add riscv32i-unknown-none-elf
$ rustup component add llvm-tools
$ cargo make hex
$ file target/riscv32i-unknown-none-elf/release/uart-rust.hex 
target/riscv32i-unknown-none-elf/release/uart-rust.hex: Intel hexadecimal object, 0x02 record length, 0x0000 offset, '02' type, data+checksum 2000DC
```

## Run

```
$ ln -s ~/src/debug_uart/upload.sh .
$ ./upload.sh target/riscv32i-unknown-none-elf/release/uart-rust.hex
```

```
$ picocom -b 1000000 /dev/ttyACM2
--snip--
Hello 2026
```
