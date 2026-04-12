all: led.hex led_breathe.hex uart.hex uart_comm.hex time.hex delay.hex sections.hex ram_test.hex counters.hex print_test.hex alloc.hex # fpu.hex

CROSS = ./xpacks/.bin/riscv-none-elf-
#CFLAGS = -O1
CFLAGS = -O1 -march=rv32i_zicsr -Wall

# override which binaries need printf
# time.elf: time.o printf.o
print_test.elf: print_test.o printf.o
alloc.elf:		alloc.o printf.o lwmem.o
fpu.elf:		fpu.o printf.o

# don't remove elf
.PRECIOUS: %.elf

%.hex: %.elf
	$(CROSS)objcopy -O ihex $< $@
	#$(CROSS)objdump -S $<

%.elf: %.o
	$(CROSS)gcc -T linker.ld -o $@ $^ -nostartfiles -Wl,--print-memory-usage
	@chmod -x $@

%.o: %.c
	$(CROSS)gcc -c $(CFLAGS) $< -o $@	\
	-I. -Ilwmem/lwmem/src/include

printf.o: printf/printf.c
	$(CROSS)gcc -c $(CFLAGS) $< -o $@	\
		-D PRINTF_DISABLE_SUPPORT_LONG_LONG

lwmem.o: lwmem/lwmem/src/lwmem/lwmem.c
	$(CROSS)gcc -c $(CFLAGS) $< -o $@	\
	-I. -Ilwmem/lwmem/src/include

setup:
	xpm init
	xpm install @xpack-dev-tools/riscv-none-elf-gcc@latest --verbose

clean:
	rm -f *.o *.elf *.hex
