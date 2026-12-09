# AN228 GD ISP PROTOCOL-IIC Rev1.0（节选）：GD 自家 ISP 命令表与逐帧流程

来源文件: AN228 GD ISP PROTOCOL-IIC.pdf（GigaDevice 应用笔记）
URL: https://www.gd32mcu.com/data/documents/applicationNote/AN228%20GD%20ISP%20PROTOCOL-IIC.pdf
文档 ref: AN228, Revision 1.0 (Oct. 2024)，31 页
抓取日期: 2026-10-19
PDF SHA-256: 14ad822a0cf5451809742507994b1b32c31117ff1f94fb916dd77ae656ecc1c4
PDF 字节数: 839829
抽取: pypdf 6.21.1 的 `extract_text`
节选页: p7..p23（命令表、GET、READ、JUMP、PROGRAM、ERASE）
说明: **这份是 GD 官方公开的唯一一份「GD ISP PROTOCOL」应用笔记，但它写的是 IIC 传输**
——本仓库不拿它当 USART 的同步帧依据（同步帧用 AN027 的 `0x7F`/`0x79` 与 ST AN3155），
只用它的**命令码表、NACK=0x1F、XOR 校验和、GET 应答格式、擦除的全局擦形态**。

## PDF 页 7（印刷页 7）
AN228 
GD ISP PROTOCOL -IIC 
7 
 
3 BOOTLOADER COMMANDS SUPPORTED 
Table 3-1. Bootloader commands supported 
Command CODE description 
GET* 0x00 Get the version of the bootloader and the 
commands supported 
READ 0x11 Read no more than 256 bytes data from 
specified address 
JUMP 0x21 Jump to an address to execute the codes there 
PROGRAM 0x31 Program no more than 256 bytes data from a 
specified address 
ERASE 0x44 Erase one or more pages of the main flash 
ENABLE ERASE/ 
PROGRAM 
PROTECTION 
0x63 Enable some pages under the protection from 
erasing or programming 
DISABLE ERASE/ 
PROGRAM 
PROTECTION  
0x73 Disable the protection from erasing or 
programming on the whole main flash 
ENABLE SECURITY 
PROTECTION  
0x82 Enable the security protection 
DISABLE SECURITY 
PROTECTION* 
0x92 Disable the security protection 
FURTHER USE  0x06  Reserved  
When the  security protection status is enabled, only  the commands marked with * are 
supported. Other commands will be replied with a non-acknowledge (NACK) byte (0x1F). 
The bootloader will response a NACK byte, when the received CODE is not one listed in the 
above table.  
To verify the data communication between the MCU and PC.  
 CHECKSUM: if the data is more than one byte, then the transmitter will calculate the 
XOR value of the data byte flow as the last sending byte, the CHECKSUM. While the 
receiver will calculate the XOR value of the data byte flow and the CHECKSUM 
received. If the transmission is correct, the XOR value calculated by the receiver will be 
0x00. 
 Complement Byte: if the data is only one byte, then the transmitter will also send the 
complement byte of the data to the receiver, and the receiver will calculate the XOR 
value of the two bytes.

## PDF 页 8（印刷页 8）
AN228 
GD ISP PROTOCOL -IIC 
8 
 
4 GET COMMAND 
Figure 4-1. GET command subroutine flow (PC) 
INIT
Send 0x00,0xFF
Wait for ACK or 
NACK
Receiving the data length 
of the following bytes 
minus 1, and the 
bootloader version
Receiving the 
commands supported
Wait for ACK or 
NACK
END
NACK
NACK
ACK
ACK

## PDF 页 9（印刷页 9）
AN228 
GD ISP PROTOCOL -IIC 
9 
 
Figure 4-2. GET command subroutine flow (bootloader) 
INIT
Check the data 
received is 0x00, 
0xFF or not
Send ACK
Send NACK
Send the data length of 
following bytes minus 
1， and the bootloader 
version
Send the commands 
supported
Send ACK
END
YES
NO

## PDF 页 10（印刷页 10）
AN228 
GD ISP PROTOCOL -IIC 
10 
 
The bootloader will send the data as follows: 
FIRST BYTE: ACK 
2nd BYTE: 0x0 A (the data length due to send minus 1, 10  commands and the bootloader 
version byte due to send) 
3rd BYTE: bootloader version 
4th BYTE: 0x00 
5th BYTE: 0x11 
6th BYTE: 0x21 
7th BYTE: 0x31 
8th BYTE: 0x44 
9th BYTE: 0x63 
10th BYTE: 0x73 
11th BYTE: 0x82 
12th BYTE: 0x92 
13th BYTE: 0x06 
14th BYTE: ACK

## PDF 页 11（印刷页 11）
AN228 
GD ISP PROTOCOL -IIC 
11 
 
5 READ COMMAND 
Figure 5-1. READ command subroutine flow (PC) 
INIT
Send 0x11,0xEE
Wait for ACK or 
NACK
Wait for ACK or 
NACK
END
ACK
ACK
NACK
NACK
Send the data length minus 
1(1byte) and its 
complement byte
Send start address (4 
bytes) and the 
CHEKSUM
Wait for ACK or 
NACK
Receiving the data 
sent by bootloader
ACK
NACK

## PDF 页 12（印刷页 12）
AN228 
GD ISP PROTOCOL -IIC 
12 
 
The PC send the byte flow to the MCU as follows: 
FIRST BYTE: 0x11 
2nd BYTE: 0xEE   
Wait for ACK 
3rd BYTE: START ADDRESS (HIGH BYTE) 
4th BYTE: START ADDRESS (MEDIUM HIGH BYTE) 
5th BYTE: START ADDRESS (MEDIUM LOW BYTE) 
6th BYTE: START ADDRESS (LOW BYTE) 
7th BYTE: CHECKSUM of the START ADDRESS 
Wait for ACK 
8th BYTE: the length of the data due to read minus 1 (0<=N<=255) 
9th BYTE: the complement byte of the 8th BYTE 
Wait for ACK 
Receiving the data flow (LSB first)

## PDF 页 13（印刷页 13）
AN228 
GD ISP PROTOCOL -IIC 
13 
 
Figure 5-2. READ command subroutine flow (bootloader) 
INIT
Send ACK
Check the data 
received is 
0x11,0xEE or not
Is the 
complement 
byte matched?
END
Receiving the data length 
minus 1 (1byte) and its 
complement byte
Receiving the start 
address (4 bytes) and the 
CHECKSUM
Is the start address 
available AND is 
the CHECKSUM 
correct?
Is the security 
protection 
enabled?
SEND ACK
Send ACK
Send the data from 
the start address
Send NACK
YES
NO
YES
YES
NO
NO
YES
NO

## PDF 页 14（印刷页 14）
AN228 
GD ISP PROTOCOL -IIC 
14 
 
6 JUMP COMMAND 
Figure 6-1. JUMP command subroutine flow (PC) 
INIT
Send 0x21,0xDE
Wait for ACK or 
NACK
Send start address (4 
bytes) and the 
CHECKSUM
Wait for ACK or 
NACK
END
ACK
NACK
ACK
NACK
 
The PC send the byte flow to the MCU as follows: 
FIRST BYTE: 0x21 
2nd BYTE: 0xDE   
Wait for ACK 
3rd BYTE: START ADDRESS (HIGH BYTE) 
4th BYTE: START ADDRESS (MEDIUM HIGH BYTE) 
5th BYTE: START ADDRESS (MEDIUM LOW BYTE) 
6th BYTE: START ADDRESS (LOW BYTE) 
7th BYTE: CHECKSUM of the START ADDRESS

## PDF 页 15（印刷页 15）
AN228 
GD ISP PROTOCOL -IIC 
15 
 
Figure 6-2. JUMP command subroutine flow (bootloader) 
INIT
Check the data 
received is 
0x21,0xDE or not
Is the security 
protection 
enabled?
Send ACK
Receiving the start 
address (4bytes) and the 
CKECKSUM
Is the start address 
available AND is 
the CHECKSUM 
correct?
Send NACK
Execute the codes 
begins at the start 
address
END
YES
NO
YES
NO
YES
NO
Send ACK
 
To execute the codes begins at the start address, the bootloader acts as follows: 
 Change the MSP value with the value stored at the start address 
 The cortex core fetches the instruction stored at the start address + 4 (reset handler)

## PDF 页 16（印刷页 16）
AN228 
GD ISP PROTOCOL -IIC 
16 
 
7 PROGRAM COMMAND 
Figure 7-1. PROGRAM command subroutine flow (PC) 
INIT
Send 0x31,0xCE
Wait for ACK or 
NACK
Send the start address 
(4bytes) and the 
CHECKSUM
Wait for ACK or 
NACK
Data length minus 1 (1 byte), data byte 
flow, CHECKSUM
Wait for ACK or 
NACK
END
ACK
NACK
ACK
ACK
NACK
NACK

## PDF 页 17（印刷页 17）
AN228 
GD ISP PROTOCOL -IIC 
17 
 
The PC send the byte flow to the MCU as follows: 
FIRST BYTE: 0x31 
2nd BYTE: 0xCE   
Wait for ACK 
3rd BYTE: START ADDRESS (HIGH BYTE) 
4th BYTE: START ADDRESS (MEDIUM HIGH BYTE) 
5th BYTE: START ADDRESS (MEDIUM LOW BYTE) 
6th BYTE: START ADDRESS (LOW BYTE) 
7th BYTE: CHECKSUM of the START ADDRESS 
Wait for ACK 
8th BYTE: the length of the data due to program minus 1 (0<=N<=255) 
DATA FLOW: N+1 bytes (LSB first) 
CHECKSUM: XOR value of the 8th BYTE and the DATA FLOW

## PDF 页 18（印刷页 18）
AN228 
GD ISP PROTOCOL -IIC 
18 
 
Figure 7-2. PROGRAM command subroutine flow (bootloader) 
INIT
Check the data 
received is 
0x31,0xCE or not
Is the security 
protection 
enabled?
Send ACK
Receiving the start 
address and the 
CHECKSUM
Is the 
CHECKSUM 
correct?
Send ACK
Receiving the data length 
minus 1 (1byte), the data byte 
flow, the CHECKSUM
Is the 
CHECKSUM 
correct?
Is the start address 
located in  flash
Is the start address 
located in the RAM
Is it option byte
Base address
Program the data from 
the start address
Program the data from 
the start address
Unlock the option byte 
area
Program the data from 
the start address
Send ACK
Option byte reload
END
Send ACK Send NACK
NO
YES
YES
YES
YES
YES
YES
YES
NO
NO
NO
NO
NO
NO
Is the start address 
located in the OTP
Program the data from 
the start address
YES

## PDF 页 19（印刷页 19）
AN228 
GD ISP PROTOCOL -IIC 
19 
 
Notes:  
 The start address should be double word (64-bit) aligned. 
 If the program area is in the main flash memory, OTP or RAM, the length of the data 
due to program should be the times of 8 respectively. If not, during the last program 
operation, the bootloader will form 8-byte first by combining several redundancy bytes 
with the original data. 
 If the start address is 0x1FFFF800, the whole option byte area should be erased before 
the new value programed.

## PDF 页 20（印刷页 20）
AN228 
GD ISP PROTOCOL -IIC 
20 
 
8 ERASE COMMAND 
Figure 8-1. ERASE command subroutine flow (PC) 
 
 
 
 
 
INIT
Send 0x44,0xBB
Send 0xFFFx and 
the CHECKSUM
Wait for ACK or 
NACK
SPECIAL
ERASE
Send the page quantity 
minus 1 (2bytes) and 
the CHECKSUM
Send page numbers  
to erase (2 bytes on 
each) and the 
CHECKSUM
Wait for ACK or 
NACK
END
ACK
ACK
NACK
NACK
YES NO
Wait for ACK or 
NACK
NACK
ACK

## PDF 页 21（印刷页 21）
AN228 
GD ISP PROTOCOL -IIC 
21 
 
The PC send the byte flow to the MCU as follows: 
FIRST BYTE: 0x44 
2nd BYTE: 0xBB 
Wait for ACK 
If special erase: 
3rd BYTE: 0xFF 
4th BYTE: 0xFx (x can be D, E, F. While D and E means flash bank1 and bank2 erase, F 
means flash mass erase. In case that GD32G5xx, only F is supported.) 
Wait for ACK 
If page erase: 
3rd and 4th BYTE: Number of pages or sectors to be erased minus 1 
5th BYTE: CHECKSUM of the 3rd and 4th bytes 
Wait for ACK 
DATA FLOW: T he serial numbers of the m ain flash pages to be erased (2 bytes on each 
number) and the CHECKSUM 
Wait for ACK

## PDF 页 22（印刷页 22）
AN228 
GD ISP PROTOCOL -IIC 
22 
 
Figure 8-2. ERASE command subroutine flow (bootloader) 
 
INIT
Check the data 
received is 
0x44,0xBB or not
Is the security 
protection 
enabled?
Send ACK
SPECIAL 
ERASE ?
Receiving the serial 
numbers of the main 
flash page to erase 
and the 
CHECKSUM
Erase the whole 
main flash
Is CHECKSUM 
correct?
Erase corresponding 
pages
Send ACK Send NACK
END
Is 0xFFFF
YES
NO
NO
NO
NO
NO
YES
YES
YES
YES
Receiving the page 
quantity minus 1 
(2byte) and 
CHECKSUM
Is CHECKSUM 
correct?
Send ACK
YES
NO

## PDF 页 23（印刷页 23）
AN228 
GD ISP PROTOCOL -IIC 
23 
 
9 ENABLE ERASE/PROGRAM PROTECTION 
COMMAND 
Figure 9-1. ENABLE ERASE/PROGRAM PROTECTION command subroutine flow (PC)  
INIT
Send 0x63,0x9C
Wait for ACK or 
NACK
Send the 3(one 
bank) or 7(two 
banks)  and its 
complement byte 
Send the start and 
end numbers of the 
protection units
Send CHECKSUM
Wait for ACK or 
NACK
END
NACKACK
ACK
NACK
Wait for ACK or 
NACK NACK
ACK
 
Notes: 
 If there is only bank0 in flash, PC send 3, and then send start and end number of two 
areas successively. While If there are two banks in flash, PC send 7, send start and 
end number of two areas successively for bank0, and then send start and end number 
of two areas successively for bank1.   
 If the bootloader gets a new ENABLE ERASE/PROGRAM PROTECTION command, 
the main flash units under the erase/program protection which were enabled by 
previous ENABLE ERASE/PROGRAM PROTECTION command are invalid. Then the 
main flash units corresponding to the new command are under the protection.
