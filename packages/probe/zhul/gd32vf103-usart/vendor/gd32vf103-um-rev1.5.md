# GD32VF103 User Manual Rev1.5（节选）：引导配置 / 存储映射 / Flash 页大小

来源文件: GD32VF103_User_Manual_Rev1.5.pdf（GigaDevice 官方文档站）
URL: https://www.gd32mcu.com/data/documents/userManual/GD32VF103_User_Manual_Rev1.5.pdf
文档 ref: GD32VF103 User Manual, Rev1.5（521 页）
抓取日期: 2026-10-19
PDF SHA-256: 7605cbe335812d8310bd146da220ce2d57ca67fe4db5d6e3ed3590e3ca98f4f5
PDF 字节数: 8128541
抽取: pypdf 6.21.1 的 `extract_text`，逐页原样拼接（本文件 SHA-256 记在包 `SOURCE`）
节选页: 印刷 p25..p29（Table 1-2 存储映射 + §1.4 Boot configuration + Table 1-3），
        印刷 p32..p33（§2.2 Flash 特性 + Table 2-1 Flash 组织，页大小 1KB、Boot loader 区）
说明: 本手册的**印刷页码与 PDF 页序号一致**（逐页对过页眉数字），所以下面两个标号相同。

## PDF 页 25（印刷页 25）
                                                                  GD32VF103 User Manual 
25 
 
maximum address range of the RISC-V is 4 -Gbyte due to its 32 -bit bus address width . 
Additionally, a pre-defined memory map is provided by the RISC-V processor to reduce the 
software complexit y of repeated implementation for different device vendors. In the map, 
some regions are used by the RISC-V system peripherals which can not be modified. 
However, the other regions are available to the vendors . Table 1-2. Memory map  of 
GD32VF103 devices shows the memory map of the GD32VF103 series devices, including 
Code, SRAM, peripheral, and other pre -defined regions. Almost each peripheral is allocated 
1KB of space. This allows simplifying the address decoding for each peripheral.  
Table 1-2. Memory map of GD32VF103 devices 
Pre-defined 
Regions 
Bus Address Peripherals 
External 
device 
AHB 
0xA000 0000 - 0xA000 0FFF EXMC - SWREG  
External RAM 
0x9000 0000 - 0x9FFF FFFF Reserved 
0x7000 0000 - 0x8FFF FFFF Reserved 
0x6000 0000 - 0x6FFF FFFF 
EXMC - 
NOR/PSRAM/SRA
M 
Peripheral AHB 
0x5000 0000 - 0x5003 FFFF USBFS 
0x4008 0000 - 0x4FFF FFFF Reserved 
0x4004 0000 - 0x4007 FFFF Reserved 
0x4002 BC00 - 0x4003 FFFF Reserved 
0x4002 B000 - 0x4002 BBFF Reserved 
0x4002 A000 - 0x4002 AFFF Reserved 
0x4002 8000 - 0x4002 9FFF Reserved 
0x4002 6800 - 0x4002 7FFF Reserved 
0x4002 6400 - 0x4002 67FF Reserved 
0x4002 6000 - 0x4002 63FF Reserved 
0x4002 5000 - 0x4002 5FFF Reserved 
0x4002 4000 - 0x4002 4FFF Reserved 
0x4002 3C00 - 0x4002 3FFF Reserved 
0x4002 3800 - 0x4002 3BFF Reserved 
0x4002 3400 - 0x4002 37FF Reserved 
0x4002 3000 - 0x4002 33FF CRC 
0x4002 2C00 - 0x4002 2FFF Reserved 
0x4002 2800 - 0x4002 2BFF Reserved 
0x4002 2400 - 0x4002 27FF Reserved 
0x4002 2000 - 0x4002 23FF FMC 
0x4002 1C00 - 0x4002 1FFF Reserved 
0x4002 1800 - 0x4002 1BFF Reserved 
0x4002 1400 - 0x4002 17FF Reserved 
0x4002 1000 - 0x4002 13FF RCU 
0x4002 0C00 - 0x4002 0FFF Reserved

## PDF 页 26（印刷页 26）
                                                                   GD32VF103 User Manual 
26 
 
Pre-defined 
Regions 
Bus Address Peripherals 
0x4002 0800 - 0x4002 0BFF Reserved 
0x4002 0400 - 0x4002 07FF DMA1 
0x4002 0000 - 0x4002 03FF DMA0 
0x4001 8400 - 0x4001 FFFF Reserved 
0x4001 8000 - 0x4001 83FF Reserved 
APB2 
0x4001 7C00 - 0x4001 7FFF Reserved 
0x4001 7800 - 0x4001 7BFF Reserved 
0x4001 7400 - 0x4001 77FF Reserved 
0x4001 7000 - 0x4001 73FF Reserved 
0x4001 6C00 - 0x4001 6FFF Reserved 
0x4001 6800 - 0x4001 6BFF Reserved 
0x4001 5C00 - 0x4001 67FF Reserved 
0x4001 5800 - 0x4001 5BFF Reserved 
0x4001 5400 - 0x4001 57FF Reserved 
0x4001 5000 - 0x4001 53FF Reserved 
0x4001 4C00 - 0x4001 4FFF Reserved 
0x4001 4800 - 0x4001 4BFF Reserved 
0x4001 4400 - 0x4001 47FF Reserved 
0x4001 4000 - 0x4001 43FF Reserved 
0x4001 3C00 - 0x4001 3FFF Reserved 
0x4001 3800 - 0x4001 3BFF USART0 
0x4001 3400 - 0x4001 37FF Reserved 
0x4001 3000 - 0x4001 33FF SPI0 
0x4001 2C00 - 0x4001 2FFF TIMER0 
0x4001 2800 - 0x4001 2BFF ADC1 
0x4001 2400 - 0x4001 27FF ADC0 
0x4001 2000 - 0x4001 23FF Reserved 
0x4001 1C00 - 0x4001 1FFF Reserved 
0x4001 1800 - 0x4001 1BFF GPIOE 
0x4001 1400 - 0x4001 17FF GPIOD 
0x4001 1000 - 0x4001 13FF GPIOC 
0x4001 0C00 - 0x4001 0FFF GPIOB 
0x4001 0800 - 0x4001 0BFF GPIOA 
0x4001 0400 - 0x4001 07FF EXTI 
0x4001 0000 - 0x4001 03FF AFIO 
APB1 
0x4000 CC00 - 0x4000 FFFF Reserved 
0x4000 C800 - 0x4000 CBFF Reserved 
0x4000 C400 - 0x4000 C7FF Reserved 
0x4000 C000 - 0x4000 C3FF Reserved 
0x4000 8000 - 0x4000 BFFF Reserved 
0x4000 7C00 - 0x4000 7FFF Reserved

## PDF 页 27（印刷页 27）
                                                                   GD32VF103 User Manual 
27 
 
Pre-defined 
Regions 
Bus Address Peripherals 
0x4000 7800 - 0x4000 7BFF Reserved 
0x4000 7400 - 0x4000 77FF DAC 
0x4000 7000 - 0x4000 73FF PMU 
0x4000 6C00 - 0x4000 6FFF BKP 
0x4000 6800 - 0x4000 6BFF CAN1 
0x4000 6400 - 0x4000 67FF CAN0 
0x4000 6000 - 0x4000 63FF 
Shared USB/CAN 
SRAM 512 bytes 
0x4000 5C00 - 0x4000 5FFF 
USB device FS 
registers   
0x4000 5800 - 0x4000 5BFF I2C1 
0x4000 5400 - 0x4000 57FF I2C0 
0x4000 5000 - 0x4000 53FF UART4 
0x4000 4C00 - 0x4000 4FFF UART3 
0x4000 4800 - 0x4000 4BFF USART2 
0x4000 4400 - 0x4000 47FF USART1 
0x4000 4000 - 0x4000 43FF Reserved 
0x4000 3C00 - 0x4000 3FFF SPI2/I2S2 
0x4000 3800 - 0x4000 3BFF SPI1/I2S1 
0x4000 3400 - 0x4000 37FF Reserved 
0x4000 3000 - 0x4000 33FF FWDGT 
0x4000 2C00 - 0x4000 2FFF WWDGT 
0x4000 2800 - 0x4000 2BFF RTC 
0x4000 2400 - 0x4000 27FF Reserved 
0x4000 2000 - 0x4000 23FF Reserved 
0x4000 1C00 - 0x4000 1FFF Reserved 
0x4000 1800 - 0x4000 1BFF Reserved 
0x4000 1400 - 0x4000 17FF TIMER6 
0x4000 1000 - 0x4000 13FF TIMER5 
0x4000 0C00 - 0x4000 0FFF TIMER4 
0x4000 0800 - 0x4000 0BFF TIMER3 
0x4000 0400 - 0x4000 07FF TIMER2 
0x4000 0000 - 0x4000 03FF TIMER1 
SRAM AHB 
0x2007 0000 - 0x3FFF FFFF Reserved 
0x2006 0000 - 0x2006 FFFF Reserved 
0x2003 0000 - 0x2005 FFFF Reserved 
0x2002 0000 - 0x2002 FFFF Reserved 
0x2001 C000 - 0x2001 FFFF Reserved 
0x2000 8000 - 0x2001 BFFF Reserved 
0x2000 0000 - 0x2000 7FFF SRAM 
Code AHB 0x1FFF F810 - 0x1FFF FFFF Reserved

## PDF 页 28（印刷页 28）
                                                                  GD32VF103 User Manual 
28 
 
Pre-defined 
Regions 
Bus Address Peripherals 
0x1FFF F800 - 0x1FFF F80F Option Bytes 
0x1FFF B000 - 0x1FFF F7FF Boot loader 
0x1FFF 7A10 - 0x1FFF AFFF Reserved 
0x1FFF 7800 - 0x1FFF 7A0F Reserved 
0x1FFF 0000 - 0x1FFF 77FF Reserved 
0x1FFE C010 - 0x1FFE FFFF Reserved 
0x1FFE C000 - 0x1FFE C00F Reserved 
0x1001 0000 - 0x1FFE BFFF Reserved 
0x1000 0000 - 0x1000 FFFF Reserved 
0x083C 0000 - 0x0FFF FFFF Reserved 
0x0802 0000 - 0x083B FFFF Reserved 
0x0800 0000 - 0x0801 FFFF Main Flash 
0x0030 0000 - 0x07FF FFFF Reserved 
0x0010 0000 - 0x002F FFFF 
Aliased to Main 
Flash or Boot loader 
0x0002 0000 - 0x000F FFFF 
0x0000 0000 - 0x0001 FFFF 
1.3.1. On-chip SRAM memory 
The GD32VF103 series of devices contain up to 32 KB of on-chip SRAM which address starts 
at 0x2000 0000. It supports byte, half-word (16 bits), and word (32 bits) accesses.  
1.3.2. On-chip flash memory overview 
The devices provide high density on-chip flash memory, which is organized as follows: 
 Up to 128KB of main flash memory. 
 Up to 18KB of information blocks for the boot loader. 
 Option bytes to configure the device. 
Refer to Flash memory controller (FMC) Chapter for more details.  
1.4. Boot configuration 
The GD32VF103 devices provide three kinds of boot sources which can be selected by the 
BOOT0 and BOOT1 pins. The details are shown in the following table.  The value on the two 
pins is latched on the 4th rising edge of CK_SYS after a reset. User can select the required 
boot source by set the BOOT0 and BOOT1 pins after a power -on reset or a system r eset. 
Once the two pins have been sampled, they are free and can be used for other purposes.

## PDF 页 29（印刷页 29）
                                                                  GD32VF103 User Manual 
29 
 
Table 1-3. Boot modes 
Selected boot source 
Boot mode selection pins 
Boot1 Boot0 
Main Flash Memory x 0 
Boot loader 0 1 
On-chip SRAM 1 1 
Note: When the boot source is hoped to be set as “Main Flash Memory”, the Boot0 pin has 
to be connected with GND definitely and can not be floating. 
The embedded boot loader is located in the System memory, which is used to reprogram the 
Flash memory. In GD32VF103 devices, the boot loader can be activated through the USART0 
(PA9 and PA10), USART1 (PD5 and PD6), USBFS in device mode (PA9, PA11 and PA12)  
interface.  
1.5. Device electronic signature 
The device electronic signature contains memory size information and the 96 -bit unique 
device ID. It is stored in the information block of the Flash memory. The 96-bit unique device 
ID is unique for any device. It can be used as serial numbers, or part of security keys, etc.

## PDF 页 32（印刷页 32）
                                                                  GD32VF103 User Manual 
32 
 
2. Flash memory controller (FMC) 
2.1. Overview 
The flash memory controller, FMC, provides all the necessary functions for the on -chip flash 
memory. There is no waiting time while CPU executes instructions stored in the flash. It also 
provides page erase, mass erase, and word/half-word program operations for flash memory. 
2.2. Characteristics 
 Up to 128KB of on-chip flash memory for instruction and data. 
 No waiting time when CPU executes instructions. 
 The flash page size is 1KB for all series. 
 Word/half-word programming, page erase and mass erase operation. 
 16B option bytes block for user application requirements. 
 Option bytes are uploaded to the option byte control registers on every system reset. 
 Flash security protection to prevent illegal code/data access.  
 Page erase/program protection to prevent unexpected operation.  
2.3. Function overview 
2.3.1. Flash memory architecture 
The flash memory consists of up to 128 KB main flash organized into 128 pages with 1 KB 
capacity per page and a 18 KB Information Block for the Boot Loader. The main flash memory 
contains a total of up to 128 pages which can be erased individually. The Table 2-1. Base 
address and size for flash memory shows the details of flash organization. 
Table 2-1. Base address and size for flash memory 
Block Name Address Range 
size 
(bytes) 
Main Flash Block 
Page 0 0x0800 0000 - 0x0800 03FF 1KB 
Page 1 0x0800 0400 - 0x0800 07FF 1KB 
Page 2 0x0800 0800 - 0x0800 0BFF 1KB 
… … … 
Page 127 0x0801 FC00 - 0x0801 FFFF 1KB 
Information Block Boot loader area 0x1FFF B000- 0x1FFF F7FF 18KB 
Option bytes Block Option bytes 0x1FFF F800 - 0x1FFF F80F 16B

## PDF 页 33（印刷页 33）
                                                                  GD32VF103 User Manual 
33 
 
Note: The Information Block stores the boot loader . This block cannot be programmed or 
erased by user. 
2.3.2. Read operations 
The flash can be addressed directly as a common memory space. Any instruction fetch and 
the data access from the flash are through the IBUS or DBUS from the CPU.  
2.3.3. Unlock the FMC_CTL registers 
After reset, the FMC_CTL registers are not accessible in write mode, and the LK bit in 
FMC_CTL register is 1. An unlocking sequence consists of two write operations to the 
FMC_KEY register to open the access to the FMC_CTL register. The two write operations are 
writing 0x45670123 and 0xCDEF89AB to the FMC_KEY register. Afte r the two write 
operations, the LK bit in FMC_CTL register is reset to 0 by hardware. The software can lock 
the FMC_CTL again by setting the LK bit in FMC_CTL register to 1. Any wrong operations to 
the FMC_KEY will set the LK bit to 1, and lock FMC_CTL register, and lead to a bus error. 
The OBPG bit and OBER bit in FMC_CTL are still protected even the FMC_CTL is unlocked. 
The unlocking sequence is two write operations, which are writing 0x45670123 and 
0xCDEF89AB to FMC_OBKEY register. And then the hardw are sets the OBWEN bit in 
FMC_CTL register to 1. The software can reset OBWEN bit to 0 to protect the OBPG bit and 
OBER bit in FMC_CTL register again. 
2.3.4. Page erase 
The FMC provides a page erase function which is used to initialize the contents of a main 
flash memory page to a high state. Each page can be erased independently without affecting 
the contents of other pages. The following steps show the access sequence of the registers 
for a page erase operation. 
 Unlock the FMC_CTL registers if necessary. 
 Check the BUSY bit in FMC_STAT registers to confirm that no flash memory operation 
is in progress (BUSY equals to 0). Otherwise, wait until the operation has finished. 
 Set the PER bit in FMC_CTL registers. 
 Write the page absolute address (0x08XX XXXX) into the FMC_ADDR registers. 
 Send the page erase command to the FMC by setting the START bit in FMC_CTL 
registers. 
 Wait until all the operations have finished by checking the value of the BUSY bit in 
FMC_STAT registers. 
 Read and verify the page if required using a DBUS access. 
When the operation is executed successful ly, the ENDF in FMC_STAT registers is set, and 
an interrupt will be triggered by FMC if the ENDIE bit in the FMC_CTL registers is set. Note 
that a correct target page address must be confirmed. Or the software may run out of control 
if the target erase page is being used to fetch codes or to access data. The FMC will not
