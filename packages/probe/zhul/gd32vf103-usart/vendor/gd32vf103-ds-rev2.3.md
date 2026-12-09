# GD32VF103 Datasheet Rev2.3（节选）：LQFP48 引脚表里的 PA9 / PA10

来源文件: GD32VF103_Datasheet_Rev2.3.pdf（GigaDevice 官方下载站）
URL: https://download.gigadevice.com/Datasheet/GD32VF103_Datasheet_Rev2.3.pdf
文档 ref: GD32VF103 Datasheet, Rev2.3
抓取日期: 2026-10-19
PDF SHA-256: 974d9ebf07ac22524bc50d31b0c57ffff3c53d5e7c6fe3ecb352eebebe429a86
PDF 字节数: 1961459
抽取: pypdf 6.21.1 的 `extract_text`
节选页: PDF p31（印刷 p30）= §2.6.3 Table 2-6「GD32VF103Cx LQFP48 pin definitions」
说明: **数据手册的印刷页码 = PDF 页序号 - 1**（页脚比 PDF 序号小 1，逐页对过），
所以下面写「PDF 页 31（印刷页 30）」。同一份表在 LQFP64（Table 2-5，印刷 p28）里
PA9/PA10 的复用功能相同。

## PDF 页 31（印刷页 30）
  GD32VF103 Datasheet 
30 
 
2.6.3. GD32VF103Cx LQFP48 pin definitions 
Table 2-6. GD32VF103Cx LQFP48 pin definitions 
GD32VF103Cx LQFP48 
Pin Name Pins 
Pin 
Type(1)  
I/O 
Level(2) Functions description 
VBAT 1 P  Default: VBAT 
PC13-
TAMPER-
RTC 
2 I/O  Default: PC13 
Alternate: TAMPER-RTC 
PC14-
OSC32IN 
3 I/O  Default: PC14 
Alternate: OSC32IN 
PC15- 
OSC32OUT 
4 I/O  Default: PC15 
Alternate: OSC32OUT 
OSCIN-PD0 5 I  Default: OSCIN 
Remap: PD0 
OSCOUT-
PD1 
6 O  Default: OSCOUT 
Remap: PD1 
NRST 7 I/O  Default: NRST 
VSSA 8 P  Default: VSSA 
VDDA 9 P  Default: VDDA 
PA0-WKUP 10 I/O  
Default: PA0 
Alternate: WKUP, USART1_CTS, ADC01_IN0, 
TIMER1_CH0_ETI, TIMER4_CH0(3) 
PA1 11 I/O  
Default: PA1 
Alternate: USART1_RTS, ADC01_IN1, 
TIMER4_CH1(3) ,TIMER1_CH1 
PA2 12 I/O  
Default: PA2 
Alternate: USART1_TX, TIMER4_CH2(3),ADC01_IN2, 
TIMER1_CH2 
PA3 13 I/O  
Default: PA3 
Alternate: USART1_RX, TIMER4_CH3(3), ADC01_IN3, 
TIMER1_CH3 
PA4 14 I/O  
Default: PA4 
Alternate: SPI0_NSS, USART1_CK, ADC01_IN4 
DAC0_OUT0 
Remap: SPI2_NSS(3)，I2S2_WS(3) 
PA5 15 I/O  Default: PA5 
Alternate: SPI0_SCK, ADC01_IN5, DAC0_OUT1 
PA6 16 I/O  
Default: PA6 
Alternate: SPI0_MISO, ADC01_IN6, TIMER2_CH0 
Remap: TIMER0_BRKIN

## PDF 页 32（印刷页 31）
  GD32VF103 Datasheet 
31 
 
GD32VF103Cx LQFP48 
Pin Name Pins 
Pin 
Type(1)  
I/O 
Level(2) Functions description 
PA7 17 I/O  
Default: PA7 
Alternate: SPI0_MOSI, ADC01_IN7, TIMER2_CH1 
Remap: TIMER0_CH0_ON 
PB0 18 I/O  
Default: PB0 
Alternate: ADC01_IN8, TIMER2_CH2  
Remap: TIMER0_CH1_ON 
PB1 19 I/O  
Default: PB1 
Alternate: ADC01_IN9, TIMER2_CH3 
Remap: TIMER0_CH2_ON 
PB2 20 I/O 5VT Default: PB2, BOOT1 
PB10 21 I/O 5VT 
Default: PB10 
Alternate: I2C1_SCL(3), USART2_TX(3) 
Remap: TIMER1_CH2 
PB11 22 I/O 5VT 
Default: PB11 
Alternate: I2C1_SDA(3), USART2_RX(3) 
Remap: TIMER1_CH3 
VSS_1 23 P  Default: VSS_1 
VDD_1 24 P  Default: VDD_1 
PB12 25 I/O 5VT 
Default: PB12 
Alternate: SPI1_NSS(3), I2S1_WS(3), I2C1_SMBA(3), 
USART2_CK(3), TIMER0_BRKIN, CAN1_RX 
PB13 26 I/O 5VT 
Default: PB13 
Alternate: SPI1_SCK(3), I2S1_CK(3), USART2_CTS(3), 
TIMER0_CH0_ON, CAN1_TX 
PB14 27 I/O 5VT 
Default: PB14 
Alternate: SPI1_MISO(3), USART2_RTS(3), 
TIMER0_CH1_ON 
PB15 28 I/O 5VT 
Default: PB15 
Alternate: SPI1_MOSI(3), TIMER0_CH2_ON, I2S1_SD(3) 
PA8 29 I/O 5VT 
Default: PA8 
Alternate: USART0_CK, TIMER0_CH0, CK_OUT0, 
USBFS_SOF 
PA9 30 I/O 5VT 
Default: PA9 
Alternate: USART0_TX, TIMER0_CH1, USBFS_VBUS 
PA10 31 I/O 5VT 
Default: PA10 
Alternate: USART0_RX, TIMER0_CH2, USBFS_ID 
PA11 32 I/O 5VT 
Default: PA11 
Alternate: USART0_CTS, CAN0_RX, TIMER0_CH3, 
USBFS_DM
