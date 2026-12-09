<!-- STC8H.pdf：72652978 字节；SHA-256 c7ac6c422f044436f9ef3444fdbec6c3e475e5b1bff95be943eb59134bc444cd；期望 c7ac6c422f044436f9ef3444fdbec6c3e475e5b1bff95be943eb59134bc444cd -->

<!-- 摘录 PDF 830..842（印刷页 793..805）：第 8 章 ISP 下载：§8.1 p.795、§8.2 流程图 p.797-798、§8.3 参考代码 p.799-805 -->

===== 印刷页 793（PDF 页 830）=====
STC8H系列技术手册  官网: www.STCAI.com   车规 MCU设计公司   【AI自动编程 / 查错 选型 助手】: help.stcaimcu.com   选型: 139 2280 5190 
深圳国芯人工智能有限公司 分销商电话: 0513-89896509 / 55012928 / 55012929 去纯技术交流论坛:www.STCAIMCU.com - 793 - 
7.12.15 使用 RTC实时时钟中断唤醒省电模式 
 
//测试工作频率为 11.0592MHz 
 
#include "stc8h.h"   //头文件见下载软件 
#include "intrins.h"   //使用_nop_()函数所必须要包含的头文件, 
//否则延时函数中调用的_nop_()函数没有被头文件引用过来，会导致编译器找不到这个而函数而报错。 
 
void main() 
{ 
 P_SW2 |= 0x80; //允许访问扩展的特殊寄存器，XFR 
 
 P0M0 = 0x00; 
 P0M1 = 0x00; 
 P1M0 = 0x00; 
 P1M1 = 0x00; 
 P2M0 = 0x00; 
 P2M1 = 0x00; 
 P3M0 = 0x00; 
 P3M1 = 0x00; 
 P4M0 = 0x00; 
 P4M1 = 0x00; 
 P5M0 = 0x00; 
 P5M1 = 0x00; 
 
 IRCDB = 0x10;  //内部高速 IRC时钟，停振后被唤醒后起振，等待多少个时钟数后给 MCU 供应时钟 
 IAP_TPS = 40;   //根据系统工作频率设置此寄存器 
     //（如果系统工作频率为 40MHz，则 IAP_TPS设置为 40； 
     //  如果系统工作频率为 22.1184MHz，则 IAP_TPS设置为 22） 
 
  
 P40 = 0; 
 
 INIYEAR = 25; 
 INIMONTH = 1; 
 INIDAY = 1; 
 INIHOUR = 12; 
 INIMIN = 0; 
 INISEC = 0; 
 INISSEC = 0; 
  
 RTCIF = 0; 
 RTCIEN = 0; 
// RTCIEN |= 0x01; //使能 1/32 秒中断 
// RTCIEN |= 0x02; //使能 1/8 秒中断 
// RTCIEN |= 0x04; //使能 1/2 秒中断 
 RTCIEN |= 0x08; //使能 1 秒中断 
// RTCIEN |= 0x10; //使能 1 分钟中断 
// RTCIEN |= 0x20; //使能 1 小时中断 
// RTCIEN |= 0x40; //使能 1 天中断 
// RTCIEN |= 0x80; //使能闹钟中断 
 
 IRC32KCR = 0x80; //启动内部低速 IRC 
 while (!(IRC32KCR & 0x01)); //等待时钟稳定 
 RTCCFG = 0x02; 
 
// X32KCR = 0xc0; //启动外部 32768 晶振

===== 印刷页 794（PDF 页 831）=====
STC8H系列技术手册  官网: www.STCAI.com   车规 MCU设计公司   【AI自动编程 / 查错 选型 助手】: help.stcaimcu.com   选型: 139 2280 5190 
深圳国芯人工智能有限公司 分销商电话: 0513-89896509 / 55012928 / 55012929 去纯技术交流论坛:www.STCAIMCU.com - 794 - 
// while (!(X32KCR & 0x01)); //等待时钟稳定 
// RTCCFG = 0x00; 
 
 RTCCR = 0x01; //启动 RTC 功能 
 RTCCFG |= 0x01; 
 while (RTCCFG & 0x01); //等待 RTC 初始化完成 
  
 EA = 1; 
  
 PCON = 0x02; 
 _nop_(); //主时钟停振/省电模式被唤醒后,MCU首先会执行此语句 
   //然后再进入中断服务程序 
 _nop_(); _nop_(); _nop_(); 
 _nop_(); _nop_(); _nop_(); 
 _nop_(); _nop_(); _nop_(); 
  
 while (1); 
} 
 
void RTC_ISR() interrupt RTC_VECTOR 
{ 
 unsigned char rtcif; 
  
 rtcif = RTCIF; 
 RTCIF &= ~rtcif; 
  
 if (rtcif & 0x08) //RTC 秒中断 
 { 
  P0++; //测试端口 
 } 
}

===== 印刷页 795（PDF 页 832）=====
STC8H系列技术手册  官网: www.STCAI.com   车规 MCU设计公司   【AI自动编程 / 查错 选型 助手】: help.stcaimcu.com   选型: 139 2280 5190 
深圳国芯人工智能有限公司 分销商电话: 0513-89896509 / 55012928 / 55012929 去纯技术交流论坛:www.STCAIMCU.com - 795 - 
8 使用第三方 MCU对 STC8H系列单片机进
行 ISP 下载范例程序 
8.1 电源控制参考电路 
STC 芯片 ISP下载需要对目标进行硬件复位才能进入 ISP下载模式。当使用第三方 MCU 对 STC芯片进
行 ISP下载时，建议使用下面的电源控制电路来实现。 
22u 0.1u 471
目标芯片电源
MCU_Vcc
SS8550
2K
电源控制脚
外部电源输入

===== 印刷页 796（PDF 页 833）=====
STC8H系列技术手册  官网: www.STCAI.com   车规 MCU设计公司   【AI自动编程 / 查错 选型 助手】: help.stcaimcu.com   选型: 139 2280 5190 
深圳国芯人工智能有限公司 分销商电话: 0513-89896509 / 55012928 / 55012929 去纯技术交流论坛:www.STCAIMCU.com - 796 - 
8.2 通信协议流程图 
 
命令头：4字节
[46H B9H 6AH 00H]
数据包长度：1字节
不包含46H和B9H
命令字节：1字节
命令参数
数据包校验和：2字节
不包含46H和B9H
命令结束：1字节
[16H]
发送数据包
命令头：4字节
[46H B9H 68H 00H]
数据包长度：1字节
不包含46H和B9H
命令字节：1字节
命令参数
数据包校验和：2字节
不包含46H和B9H
命令结束：1字节
[16H]
接收数据包
 
串口初始化
开始
握手
设置参数
准备编程
擦除FLASH
写用户代码
结束
设置最低波特率
（建议为2400）
设置偶校验方式
设置8位数据位
设置1位停止位
串口初始化
总体流程
模块结束

===== 印刷页 797（PDF 页 834）=====
STC8H系列技术手册  官网: www.STCAI.com   车规 MCU设计公司   【AI自动编程 / 查错 选型 助手】: help.stcaimcu.com   选型: 139 2280 5190 
深圳国芯人工智能有限公司 分销商电话: 0513-89896509 / 55012928 / 55012929 去纯技术交流论坛:www.STCAIMCU.com - 797 - 
发送7FH
握手
接收到完整的
数据包？ N
Y
发送数据包
设置参数
接收到完整的
数据包？
N
Y
设置命令字节：01H
设置命令参数：
参数1：00H
参数2：00H
参数3：重装数高字节
参数4：重装数低字节
参数5：00H
参数6：00H
参数7：00H
接收到的
数据正确？
Y
出错处理
N
模块结束
重装数为串口
最高波特率对应
定时器的重装数
计算方法可参考
范例或串口章节
模块结束
设置串口最高波特率
 
发送数据包
准备编程
接收到完整的
数据包？
N
Y
设置命令字节：05H
设置命令参数：
参数1：00H
参数2：00H
参数3：5AH
参数4：A5H
接收到的
数据正确？
Y
出错处理
N
发送数据包
擦除Flash
接收到完整的
数据包？
N
Y
设置命令字节：03H
设置命令参数：
参数1：00H
参数2：00H
参数3：5AH
参数4：A5H
接收到的
数据正确？
Y
出错处理
N
模块结束 模块结束

===== 印刷页 798（PDF 页 835）=====
STC8H系列技术手册  官网: www.STCAI.com   车规 MCU设计公司   【AI自动编程 / 查错 选型 助手】: help.stcaimcu.com   选型: 139 2280 5190 
深圳国芯人工智能有限公司 分销商电话: 0513-89896509 / 55012928 / 55012929 去纯技术交流论坛:www.STCAIMCU.com - 798 - 
发送数据包
写用户代码
接收到完整的
数据包？
N
Y
设置命令字节：22H
设置命令参数：
参数1：目标地址高字节
参数2：目标地址低字节
参数3：5AH
参数4：A5H
参数5：代码字节1
参数6：代码字节2
……
接收到的
数据正确？
Y
出错处理
N
Y
代码下载完成？
N
设置命令字节：02H
模块结束

===== 印刷页 799（PDF 页 836）=====
STC8H系列技术手册  官网: www.STCAI.com   车规 MCU设计公司   【AI自动编程 / 查错 选型 助手】: help.stcaimcu.com   选型: 139 2280 5190 
深圳国芯人工智能有限公司 分销商电话: 0513-89896509 / 55012928 / 55012929 去纯技术交流论坛:www.STCAIMCU.com - 799 - 
8.3 参考代码（C 语言） 
C语言代码 
 
//注意:使用本代码对 STC8H系列的单片机进行下载时,必须要执行了 Download代码之后, 
//才能给目标芯片上电,否则目标芯片将无法正确下载 
 
#include "stc8h.h" 
 
typedef bit  BOOL; 
typedef unsigned char BYTE; 
typedef unsigned short WORD; 
 
//宏、常量定义 
#define FALSE 0 
#define TRUE 1 
#define LOBYTE(w) ((BYTE)(WORD)(w)) 
#define HIBYTE(w) ((BYTE)((WORD)(w) >> 8)) 
 
#define MINBAUD 2400L 
#define MAXBAUD 115200L 
 
#define FOSC 11059200L //主控芯片工作频率 
#define BR(n) (65536 - (FOSC/(n)+2) /4) //主控芯片串口波特率计算公式 
   //加 2 操作是为了让 Keil编译器 
   //自动实现四舍五入运算 
#define T1MS (65536 - FOSC/1000) //主控芯片 1ms定时初值 
 
#define FUSER 24000000L //STC8H 系列目标芯片工作频率 
#define RL(n) (65536 - (FUSER/(n)+2) /4) //STC8H 系列目标芯片串口波特率计算公式 
   //加 2 操作是为了让 Keil编译器 
   //自动实现四舍五入运算 
 
//变量定义 
BOOL f1ms; //1ms 标志位 
BOOL UartBusy; //串口发送忙标志位 
BOOL UartReceived; //串口数据接收完成标志位 
BYTE UartRecvStep; //串口数据接收控制 
BYTE TimeOut; //串口通讯超时计数器 
BYTE xdata TxBuffer[256]; //串口数据发送缓冲区 
BYTE xdata RxBuffer[256]; //串口数据接收缓冲区 
char code DEMO[256]; //演示代码数据 
 
//函数声明 
void Initial(void); 
void DelayXms(WORD x); 
BYTE UartSend(BYTE dat); 
void CommInit(void); 
void CommSend(BYTE size); 
BOOL Download(BYTE *pdat, long size); 
 
//主函数入口 
void main(void) 
{ 
 P3M0 = 0x00; 
 P3M1 = 0x00; 
 
 Initial();

===== 印刷页 800（PDF 页 837）=====
STC8H系列技术手册  官网: www.STCAI.com   车规 MCU设计公司   【AI自动编程 / 查错 选型 助手】: help.stcaimcu.com   选型: 139 2280 5190 
深圳国芯人工智能有限公司 分销商电话: 0513-89896509 / 55012928 / 55012929 去纯技术交流论坛:www.STCAIMCU.com - 800 - 
 if (Download(DEMO, 256)) 
 { 
  //下载成功 
  P3 = 0xff; 
  DelayXms(500); 
  P3 = 0x00; 
  DelayXms(500); 
  P3 = 0xff; 
  DelayXms(500); 
  P3 = 0x00; 
  DelayXms(500); 
  P3 = 0xff; 
  DelayXms(500); 
  P3 = 0x00; 
  DelayXms(500); 
  P3 = 0xff; 
 } 
 else 
 { 
  //下载失败 
  P3 = 0xff; 
  DelayXms(500); 
  P3 = 0xf3; 
  DelayXms(500); 
  P3 = 0xff; 
  DelayXms(500); 
  P3 = 0xf3; 
  DelayXms(500); 
  P3 = 0xff; 
  DelayXms(500); 
  P3 = 0xf3; 
  DelayXms(500); 
  P3 = 0xff; 
 } 
  
 while (1); 
} 
 
//1ms 定时器中断服务程序 
void tm0(void) interrupt 1 
{ 
 static BYTE Counter100; 
  
 f1ms = TRUE; 
 if (Counter100-- == 0) 
 { 
  Counter100 = 100; 
  if (TimeOut) TimeOut--; 
 } 
} 
 
//串口中断服务程序 
void uart(void) interrupt 4 
{ 
 static WORD RecvSum; 
 static BYTE RecvIndex; 
 static BYTE RecvCount; 
 BYTE dat;

===== 印刷页 801（PDF 页 838）=====
STC8H系列技术手册  官网: www.STCAI.com   车规 MCU设计公司   【AI自动编程 / 查错 选型 助手】: help.stcaimcu.com   选型: 139 2280 5190 
深圳国芯人工智能有限公司 分销商电话: 0513-89896509 / 55012928 / 55012929 去纯技术交流论坛:www.STCAIMCU.com - 801 - 
 if (TI) 
 {  
  TI = 0; 
  UartBusy = FALSE; 
 } 
  
 if (RI) 
 { 
  RI = 0; 
  dat = SBUF; 
  switch (UartRecvStep) 
  { 
  case 1: 
   if (dat != 0xb9) goto L_CheckFirst; 
   UartRecvStep++; 
   break; 
  case 2: 
   if (dat != 0x68) goto L_CheckFirst; 
   UartRecvStep++; 
   break; 
  case 3: 
   if (dat != 0x00) goto L_CheckFirst; 
   UartRecvStep++; 
   break; 
  case 4: 
   RecvSum = 0x68 + dat; 
   RecvCount = dat - 6; 
   RecvIndex = 0; 
   UartRecvStep++; 
   break; 
  case 5: 
   RecvSum += dat; 
   RxBuffer[RecvIndex++] = dat; 
   if (RecvIndex == RecvCount) UartRecvStep++; 
   break; 
  case 6: 
   if (dat != HIBYTE(RecvSum)) goto L_CheckFirst; 
   UartRecvStep++; 
   break; 
  case 7: 
   if (dat != LOBYTE(RecvSum)) goto L_CheckFirst; 
   UartRecvStep++; 
   break; 
  case 8: 
   if (dat != 0x16) goto L_CheckFirst; 
   UartReceived = TRUE; 
   UartRecvStep++; 
   break; 
L_CheckFirst: 
  case 0: 
  default: 
   CommInit(); 
   UartRecvStep = (dat == 0x46 ? 1 : 0); 
   break; 
  } 
 } 
} 
 
//系统初始化

===== 印刷页 802（PDF 页 839）=====
STC8H系列技术手册  官网: www.STCAI.com   车规 MCU设计公司   【AI自动编程 / 查错 选型 助手】: help.stcaimcu.com   选型: 139 2280 5190 
深圳国芯人工智能有限公司 分销商电话: 0513-89896509 / 55012928 / 55012929 去纯技术交流论坛:www.STCAIMCU.com - 802 - 
void Initial(void) 
{ 
 UartBusy = FALSE; 
 
 SCON = 0xd0; //串口数据模式必须为 8 位数据+1位偶检验 
 AUXR = 0xc0; 
 TMOD = 0x00; 
 TH0 = HIBYTE(T1MS); 
 TL0 = LOBYTE(T1MS); 
 TR0 = 1; 
 TH1 = HIBYTE(BR(MINBAUD)); 
 TL1 = LOBYTE(BR(MINBAUD)); 
 TR1 = 1; 
 ET0 = 1; 
 ES = 1; 
 EA = 1; 
} 
 
//Xms 延时程序 
void DelayXms(WORD x) 
{ 
 do 
 { 
  f1ms = FALSE; 
  while (!f1ms); 
 } while (x--); 
} 
 
//串口数据发送程序 
BYTE UartSend(BYTE dat) 
{ 
 while (UartBusy); 
  
 UartBusy = TRUE; 
 ACC = dat; 
 TB8 = P; 
 SBUF = ACC; 
  
 return dat; 
} 
 
//串口通讯初始化 
void CommInit(void) 
{ 
 UartRecvStep = 0; 
 TimeOut = 20; 
 UartReceived = FALSE; 
} 
 
//发送串口通讯数据包 
void CommSend(BYTE size) 
{ 
 WORD sum; 
 BYTE i; 
  
 UartSend(0x46); 
 UartSend(0xb9); 
 UartSend(0x6a); 
 UartSend(0x00);

===== 印刷页 803（PDF 页 840）=====
STC8H系列技术手册  官网: www.STCAI.com   车规 MCU设计公司   【AI自动编程 / 查错 选型 助手】: help.stcaimcu.com   选型: 139 2280 5190 
深圳国芯人工智能有限公司 分销商电话: 0513-89896509 / 55012928 / 55012929 去纯技术交流论坛:www.STCAIMCU.com - 803 - 
 sum = size + 6 + 0x6a; 
 UartSend(size + 6); 
 for (i=0; i<size; i++) 
 { 
  sum += UartSend(TxBuffer[i]); 
 } 
 UartSend(HIBYTE(sum)); 
 UartSend(LOBYTE(sum)); 
 UartSend(0x16); 
 while (UartBusy); 
 
 CommInit(); 
} 
 
//对 STC15H 系列的芯片进行 ISP下载程序 
BOOL Download(BYTE *pdat, long size) 
{ 
 BYTE arg; 
 BYTE offset; 
 BYTE cnt; 
 WORD addr; 
  
 //握手 
 CommInit(); 
 while (1) 
 { 
  if (UartRecvStep == 0) 
  { 
   UartSend(0x7f); 
   DelayXms(10); 
  } 
  if (UartReceived) 
  { 
   arg = RxBuffer[4]; 
   if (RxBuffer[0] == 0x50) break; 
   return FALSE; 
  } 
 } 
 
 //设置参数(设置从芯片使用最高的波特率以及等待时间等参数) 
 TxBuffer[0] = 0x01; 
 TxBuffer[1] = arg; 
 TxBuffer[2] = 0x40; 
 TxBuffer[3] = HIBYTE(RL(MAXBAUD)); 
 TxBuffer[4] = LOBYTE(RL(MAXBAUD)); 
 TxBuffer[5] = 0x00; 
 TxBuffer[6] = 0x00; 
 TxBuffer[7] = 0x97; 
 CommSend(8); 
 while (1) 
 { 
  if (TimeOut == 0) return FALSE; 
  if (UartReceived) 
  { 
   if (RxBuffer[0] == 0x01) break; 
   return FALSE; 
  } 
 }

===== 印刷页 804（PDF 页 841）=====
STC8H系列技术手册  官网: www.STCAI.com   车规 MCU设计公司   【AI自动编程 / 查错 选型 助手】: help.stcaimcu.com   选型: 139 2280 5190 
深圳国芯人工智能有限公司 分销商电话: 0513-89896509 / 55012928 / 55012929 去纯技术交流论坛:www.STCAIMCU.com - 804 - 
 //准备 
 TH1 = HIBYTE(BR(MAXBAUD)); 
 TL1 = LOBYTE(BR(MAXBAUD)); 
 DelayXms(10); 
 TxBuffer[0] = 0x05; 
 TxBuffer[1] = 0x00; 
 TxBuffer[2] = 0x00; 
 TxBuffer[3] = 0x5a; 
 TxBuffer[4] = 0xa5; 
 CommSend(5); 
 while (1) 
 { 
  if (TimeOut == 0) return FALSE; 
  if (UartReceived) 
  { 
   if (RxBuffer[0] == 0x05) break; 
   return FALSE; 
  } 
 } 
  
 //擦除 
 DelayXms(10); 
 TxBuffer[0] = 0x03; 
 TxBuffer[1] = 0x00; 
 TxBuffer[2] = 0x00; 
 TxBuffer[3] = 0x5a; 
 TxBuffer[4] = 0xa5; 
 CommSend(5); 
 TimeOut = 100; 
 while (1) 
 { 
  if (TimeOut == 0) return FALSE; 
  if (UartReceived) 
  { 
   if (RxBuffer[0] == 0x03) break; 
   return FALSE; 
  } 
 } 
 
 //写用户代码 
 DelayXms(10); 
 addr = 0; 
 TxBuffer[0] = 0x22; 
 TxBuffer[3] = 0x5a; 
 TxBuffer[4] = 0xa5; 
 offset = 5; 
 while (addr < size) 
 { 
  TxBuffer[1] = HIBYTE(addr); 
  TxBuffer[2] = LOBYTE(addr); 
  cnt = 0; 
  while (addr < size) 
  { 
   TxBuffer[cnt+offset] = pdat[addr]; 
   addr++; 
   cnt++; 
   if (cnt >= 128) break; 
  } 
  CommSend(cnt + offset);

===== 印刷页 805（PDF 页 842）=====
STC8H系列技术手册  官网: www.STCAI.com   车规 MCU设计公司   【AI自动编程 / 查错 选型 助手】: help.stcaimcu.com   选型: 139 2280 5190 
深圳国芯人工智能有限公司 分销商电话: 0513-89896509 / 55012928 / 55012929 去纯技术交流论坛:www.STCAIMCU.com - 805 - 
  while (1) 
  { 
   if (TimeOut == 0) return FALSE; 
   if (UartReceived) 
   { 
    if ((RxBuffer[0] == 0x02) && (RxBuffer[1] == 'T')) break; 
    return FALSE; 
   } 
  } 
  TxBuffer[0] = 0x02; 
 } 
 
 ////写硬件选项 
 ////如果不需要修改硬件选项,此步骤可直接跳过,此时所有的硬件选项 
 ////都维持不变,MCU的频率为上一次所调节频率 
 ////若写硬件选项,MCU 的内部 IRC 频率将被固定写为 24M, ,其他选项恢复为出厂设置 
 ////建议:第一次使用 AiCube-ISP下载软件将从芯片的硬件选项设置好 
 ////以后再使用主芯片对从芯片下载程序时不写硬件选项 
 //DelayXms(10); 
 //for (cnt=0; cnt<128; cnt++) 
 //{ 
 // TxBuffer[cnt] = 0xff; 
 //} 
 //TxBuffer[0] = 0x04; 
 //TxBuffer[1] = 0x00; 
 //TxBuffer[2] = 0x00; 
 //TxBuffer[3] = 0x5a; 
 //TxBuffer[4] = 0xa5; 
 //TxBuffer[33] = arg; 
 //TxBuffer[34] = 0x00; 
 //TxBuffer[35] = 0x01; 
 //TxBuffer[41] = 0xbf;  
 //TxBuffer[42] = 0xbd; //P5.4 为 IO口 
 ////TxBuffer[42] = 0xad; //P5.4 为复位脚 
 //TxBuffer[43] = 0xf7; 
 //TxBuffer[44] = 0xff;  
 //CommSend(45); 
 //while (1) 
 //{ 
 // if (TimeOut == 0) return FALSE; 
 // if (UartReceived) 
 // { 
 //  if ((RxBuffer[0] == 0x04) && (RxBuffer[1] == 'T')) break; 
 //  return FALSE; 
 // } 
 //} 
 
 //下载完成 
 return TRUE; 
} 
 
char code DEMO[256] =  
{ 
 0x80,0x00,0x75,0xB2,0xFF ,0x75,0xB1,0x00,0x05,0xB0,0x11,0x0E,0x80,0xFA,0xD8,0xFE, 
 0xD9,0xFC,0x22, 
};

<!-- 摘录 PDF 454..455（印刷页 417..418）：§4.5 STC8H8K64U 选型表与存储器：64K Flash / 128 B DATA / 128 B IDATA / 8192 B XDATA p.417-418 -->

===== 印刷页 417（PDF 页 454）=====
STC8H系列技术手册  官网: www.STCAI.com   车规 MCU设计公司   【AI自动编程 / 查错 选型 助手】: help.stcaimcu.com   选型: 139 2280 5190 
深圳国芯人工智能有限公司 分销商电话: 0513-89896509 / 55012928 / 55012929 去纯技术交流论坛:www.STCAIMCU.com - 417 - 
4.5 STC8H8K64U-45I-LQFP/QFN-64/48/44/32,TSSOP20,SKDIP28,PDIP40,SOP16,USB 型 
4.5.1 特性及价格（有 16 位硬件乘除法器 MDU16，USB型） 
➢ 选型价格（不需要外部晶振、不需要外部复位，12位 ADC，15 通道） 
单
片
机
型
号 
工
作
电
压
（V
） 
Flash
程
序
存
储
器  10
万
次  
字
节 
idata
，
内
部
传
统8051 RAM  
字
节 
xdata
，
内
部
大
容
量
扩
展SRAM  
字
节 
强
大
的
双DPTR
可
增
可
减 
EEPROM  10
万
次  
字
节 
I/O
口
最
多
数
量 
INT0 / INT1 / INT2 / INT3 / INT4  
上
升
沿 / 
下
降
沿
中
断  
可
掉
电
唤
醒 
所
有
的I/O
口
均
支
持
中
断  
并
可
掉
电
唤
醒 
DMA  8080/6800
接
口LCM
模
块
驱
动(8
位
和16
位) 
RTC
实
时
时
钟 
DMA  
串
口
，
可
实
现LIN
， 
可
掉
电
唤
醒 
全
速USB 
DMA  SPI  
并
可
掉
电
唤
醒 
I2C  
并
可
掉
电
唤
醒 
MDU16
硬
件16
位
乘
除
法
器 
定
时
器/
计
数
器
（T0/T1/T2/T3/T4
外
部
管
脚  
也
可
掉
电
唤
醒
） 
16
位
高
级PWM
定
时
器 
互
补
对
称
死
区
控
制 
掉
电
唤
醒  
专
用
定
时
器 
DMA  15
路
高
速ADC
（8
路PWM
可
当8
路D/A
使
用
） 
比
较
器
（
可
当1
路A/D
，
可
作
外
部
掉
电
检
测
） 
内
部
低
压
检
测
中
断  
并
可
掉
电
唤
醒 
看
门
狗 
复
位
定
时
器 
内
部
高
可
靠
复
位
（
可
选
复
位
门
槛
电
压
） 
内
部
高
精
准
时
钟
（40MHz
以
下
可
调
）
追
频 
可
对
外
输
出
时
钟
及
复
位 
可
设
置
下
次
更
新
程
序
需
口
令 
支
持RS485
下
载 
程
序
加
密
后
传
输
（
防
拦
截
），
结
合
发
布
用
户
项
目
下
载
程
序
，
超
级
绝
配 
硬
件USB
－HID
免
驱
下
载 
和 USB
直
接
仿
真 
价
格
及
封
装 
供
货
信
息 
LQFP64 / QFN64 
LQFP48 / QFN48 
LQFP44 
LQFP32 /
【QFN32 - RMB0.1
】 
SOP28<18mm*7.5mm> 
TSSOP28  <9.7mm*4.4mm> 
TSSOP20  <6.5mm*6.5mm> 
SOP16 
STC8H8K32U 1.9-5.5 32K 256 8K 2 32K 60 有 有 有 有 4 有 有 有 有 5 8 有 12 位 有 有 有 4级 有 是 是 是 是 ¥2.2 ¥1.9 ¥2.0 ¥1.9 暂无  ¥1.6 ¥1.6 
现 
货 STC8H8K64U 1.9-5.5 64K 256 8K 2 IAP 60 有 有 有 有 4 有 有 有 有 5 8 有 12 位 有 有 有 4级 有 是 是 是 是 ¥2.5 ¥2.2 ¥2.3 ¥1.9 暂无 ¥1.9 ¥1.6 ¥1.6 
有 PDIP40（¥ 3.3）和 SKDIP28（¥ 2.5）封装的现货 
➢ 内核 
✓ 超高速 8051内核（1T），比传统 8051同频约快 12倍以上 
✓ 指令代码完全兼容传统 8051 
✓ 22个中断源，4级中断优先级 
✓ 支持在线仿真 
➢ 工作电压 
✓ 1.9V~5.5V 
➢ 工作温度 
✓ -20℃ ~ 65℃（传统商规：内部高速 IRC时钟温漂-0.76% ~ +0.98%），工作频率 <= 40MHz 
✓ -40℃ ~ 85℃（传统工规：内部高速 IRC时钟温漂±1.3％），工作频率 <= 40MHz 
✓ -40℃ ~ 105℃（车规 AEC-Q100 Grade 2：内部高速 IRC时钟温漂±2％），工作频率 <= 30MHz（当温度
高于 85℃时，如有通讯需求，可使用外部 30MHz及以下晶振，车规晶振/￥0.38） 
✓ -40℃ ~ 125℃（车规 AEC-Q100 Grade 1：内部高速 IRC时钟温漂±3％），当温度高于 85℃时，如有通
讯需求，请使用外部 30MHz 及以下的晶振，车规晶振/￥0.38。 
➢ Flash 存储器 
✓ 最大 64K字节 FLASH程序存储器（ROM），用于存储用户代码 
✓ 支持用户配置 EEPROM大小，512字节单页擦除，擦写次数可达 10万次以上 
✓ 支持在系统编程方式（ISP）更新用户应用程序，无需专用编程器 
✓ 支持单芯片仿真，无需专用仿真器，理论断点个数无限制

===== 印刷页 418（PDF 页 455）=====
STC8H系列技术手册  官网: www.STCAI.com   车规 MCU设计公司   【AI自动编程 / 查错 选型 助手】: help.stcaimcu.com   选型: 139 2280 5190 
深圳国芯人工智能有限公司 分销商电话: 0513-89896509 / 55012928 / 55012929 去纯技术交流论坛:www.STCAIMCU.com - 418 - 
➢ SRAM 
✓ 128字节内部直接访问 RAM（DATA，C语言程序中使用 data 关键字进行声明） 
✓ 128字节内部间接访问 RAM（IDATA，C语言程序中使用 idata 关键字进行声明） 
✓ 8192字节内部扩展 RAM（内部 XDATA，C 语言程序中使用 xdata 关键字进行声明） 
✓ 1280字节 USB 数据 RAM 
➢ 时钟控制 
✓ 内部高精度、高稳定的高速 IRC 时钟（40MHz 及以下，ISP 编程时选择或手动输入，还可以用户软件分
频到较低的频率工作，如 100KHz） 
 误差±0.3%（常温下 25℃） 
 -0.76% ~ +0.98%温漂（传统商规温度范围：-20℃ ~ 65℃，以 25℃为中心点） 
 -1.35% ~ +1.30%温漂（传统工规温度范围：-40℃ ~ 85℃，以 25℃为中心点） 
 ±2% ~ ±2%温漂（车规 AEC-Q100 Grade 2温度范围：-40℃ ~ 105℃，以 32.5℃为中心点） 
 ±3% ~ ±3%温漂（车规 AEC-Q100 Grade 1温度范围：-40℃ ~ 125℃，以 42.5℃为中心点） 
【注意 STC8H8K64U工作温度】： 
 工作在工规温度范围-40℃ ~ 85℃时，工作频率可以 <= 40MHz 
 工作在车规温度范围-40℃ ~ 125℃时，工作频率可以 <= 30MHz，车规常用频率：24/16/12MHz 
 当对内部时钟频率误差无要求时，建议直接使用内部高速 IRC时钟 
 如对内部时钟频率误差有要求时，请使用外部车规晶振/￥0.38 
✓ 内部 32KHz低速 IRC（为了低功耗，省去了温度补偿和电压补偿电路，误差较大） 
✓ 外部晶振（40MHz及以下）和外部时钟 
用户可自由选择上面的 3种时钟源 
（芯片上电工作过程：上电复位/复位脚复位/看门狗复位/低压检测复位时，芯片默认从 ISP 系统程序开始执行代
码，此时固定使用内部24MHz的高速 IRC时钟，当需要下载用户程序且下载完成后复位到用户程序区或者不需
要下载直接复位到用户程序区时，默认会使用上次用户下载时所调节的高速 IRC 时钟，如果用户程序需要使用
外部高速晶振、外部 32.768KHz晶振或者内部 30KHz低速 IRC，则需要用户软件先启动相应的时钟，然后通过
设置 CLKSEL寄存器进行切换） 
➢ 复位 
✓ 硬件复位 
 上电复位，实测电压值为 1.69V~1.82V。（在芯片未使能低压复位功能时有效） 
上电复位电压由一个上限电压和一个下限电压组成的电压范围，当工作电压从 5V/3.3V 向下掉到上
电复位的下限门槛电压时，芯片处于复位状态；当电压从0V上升到上电复位的上限门槛电压时，芯
片解除复位状态。 
 复位脚复位， 出厂时P5.4默认为 I/O口，ISP 下载时可将 P5.4管脚设置为复位脚 （注意： 当设置P5.4
管脚为复位脚时，复位电平为低电平） 
 看门狗溢出复位 
 低压检测复位，提供 4级低压检测电压：1.9V、2.3V、2.8V、3.7V。 
每级低压检测电压都是由一个上限电压和一个下限电压组成的电压范围，当工作电压从 5V/3.3V 向
下掉到低压检测的下限门槛电压时，低压检测生效；当电压从 0V 上升到低压检测的上限门槛电压
时，低压检测生效。 
✓ 软件复位 
 软件方式写复位触发寄存器 
➢ 中断 
✓ 提供 22个中断源：INT0（支持上升沿和下降沿中断）、INT1（支持上升沿和下降沿中断）、INT2（只支
持下降沿中断）、INT3（只支持下降沿中断）、INT4（只支持下降沿中断）、定时器 0、定时器 1、定时

<!-- 摘录 PDF 870..873（印刷页 833..836）：第 10 章 存储器：§10.1 p.833、§10.2 容量表 p.834、§10.2.1 p.834-835、AUXR p.836 -->

===== 印刷页 833（PDF 页 870）=====
STC8H系列技术手册  官网: www.STCAI.com   车规 MCU设计公司   【AI自动编程 / 查错 选型 助手】: help.stcaimcu.com   选型: 139 2280 5190 
深圳国芯人工智能有限公司 分销商电话: 0513-89896509 / 55012928 / 55012929 去纯技术交流论坛:www.STCAIMCU.com - 833 - 
10 存储器，在哪存储重要参数，全球唯一 ID 号 
STC8H 系列单片机的程序存储器和数据存储器是各自独立编址的。 由于没有提供访问外部程序存储
器的总线，所有单片机的所有程序存储器都是片上 Flash 存储器，不能访问外部程序存储器。 
STC8H 系列单片机内部集成了大容量的数据存储器。STC8H 系列单片机内部的数据存储器在物理
和逻辑上都分为两个地址空间:内部 RAM(256 字节)和内部扩展 RAM。其中内部 RAM 的高 128 字节的
数据存储器与特殊功能寄存器(SFRs)地址重叠，实际使用时通过不同的寻址方式加以区分。 
10.1 程序存储器 
程序存储器用于存放用户程序、数据以及表格等信息。 
单片机复位后，程序计数器(PC)的内容为0000H，从0000H单元开始执行程序。另外中断服务程序的入口
地址(又称中断向量)也位于程序存储器单元。在程序存储器中，每个中断都有一个固定的入口地址，当中断
发生并得到响应后，单片机就会自动跳转到相应的中断入口地址去执行程序。外部中断0（INT0）的中断服务
程序的入口地址是0003H， 定时器/计数器0（TIMER0）中断服务程序的入口地址是000BH，外部中断1（INT1）
的中断服务程序的入口地址是 0013H，定时器/计数器 1（TIMER1）的中断服务程序的入口地址是 001BH 等。
更多的中断服务程序的入口地址(中断向量)请参考中断介绍章节。 
由于相邻中断入口地址的间隔区间仅仅有 8 个字节，一般情况下无法保存完整的中断服务程序，因此在
中断响应的地址区域存放一条无条件转移指令，指向真正存放中断服务程序的空间去执行。 
STC8 系列单片机中都包含有Flash数据存储器（EEPROM）。以字节为单位进行读/写数据，以512字节为
页单位进行擦除，可在线反复编程擦写10 万次以上，提高了使用的灵活性和方便性。

===== 印刷页 834（PDF 页 871）=====
STC8H系列技术手册  官网: www.STCAI.com   车规 MCU设计公司   【AI自动编程 / 查错 选型 助手】: help.stcaimcu.com   选型: 139 2280 5190 
深圳国芯人工智能有限公司 分销商电话: 0513-89896509 / 55012928 / 55012929 去纯技术交流论坛:www.STCAIMCU.com - 834 - 
10.2 数据存储器 
STC8H 系列单片机内部集成的 RAM可用于存放程序执行的中间结果和过程数据。 
单片机系列 
内部直接访问 RAM 
（DATA） 
内部间接访问 RAM 
（IDATA） 
内部扩展 RAM 
（XDATA） 
STC8H1K08系列 128 字节 128 字节 1024 字节 
STC8H1K28系列 128 字节 128 字节 1024 字节 
STC8H3K64S4 系列 128 字节 128 字节 3072 字节 
STC8H3K64S2 系列 128 字节 128 字节 3072 字节 
STC8H8K64U 系列 128 字节 128 字节 8192 字节 
STC8H4K64TL 系列 128 字节 128 字节 4096 字节 
STC8H4K64TLCD 系列 128 字节 128 字节 4096 字节 
STC8H1K08T 系列 128 字节 128 字节 1024 字节 
STC8H2K12U 系列 128 字节 128 字节 1024+1280 字节 
STC8H2K32U系列 128 字节 128 字节 1024+1280 字节 
 
10.2.1 内部 RAM 
内部RAM共256 字节，可分为 2 个部分：低 128字节 RAM和高 128字节 RAM。低 128字节的数据存储
器与传统 8051 兼容，既可直接寻址也可间接寻址。高 128 字节 RAM（在 8052 中扩展了高 128 字节 RAM）
与特殊功能寄存器区共用相同的逻辑地址，都使用 80H~FFH，但在物理上是分别独立的，使用时通过不同的
寻址方式加以区分。高 128字节 RAM只能间接寻址，特殊功能寄存器区只可直接寻址。 
内部 RAM的结构如下图所示： 
 
低 128 字节 RAM 也称通用 RAM 区。通用 RAM 区又可分为工作寄存器组区，可位寻址区，用户
RAM 区和堆栈区。工作寄存器组区地址从 00H~1FH共 32字节单元，分为 4 组，每一组称为一个寄存器
FFH 
 FFH 
80H 
80H 
7FH 
00H 
08H 
10H 
18H 
20H 
2FH 
30H 
07H 
0FH 
17H 
1FH 
寄存器组 0 
寄存器组 1 
寄存器组 2 
 
寄存器组 3 
 
可位寻址区 
直接寻址 
间接寻址 
 直接寻址 
内部 256 字节 RAM 
 
SFRs 
 
寄存器组，通
过 PSW中的
RS0 和 RS1进
行选择

===== 印刷页 835（PDF 页 872）=====
STC8H系列技术手册  官网: www.STCAI.com   车规 MCU设计公司   【AI自动编程 / 查错 选型 助手】: help.stcaimcu.com   选型: 139 2280 5190 
深圳国芯人工智能有限公司 分销商电话: 0513-89896509 / 55012928 / 55012929 去纯技术交流论坛:www.STCAIMCU.com - 835 - 
组，每组包含 8 个 8 位的工作寄存器，编号均为 R0 ~ R7，但属于不同的物理空间。通过使用工作寄存器
组，可以提高运算速度。R0~R7 是常用的寄存器，提供 4 组是因为 1 组往往不够用。程序状态字 PSW寄存器
中的 RS1和 RS0组合决定当前使用的工作寄存器组，见下面 PSW寄存器的介绍。 
 
10.2.2 程序状态寄存器（PSW） 
符号 地址 B7 B6 B5 B4 B3 B2 B1 B0 
PSW D0H CY AC F0 RS1 RS0 OV F1 P 
CY：进/借位标志位。 
AC：辅助进/借位标志位。 
F0：用户标志位 0。 
RS1，RS0：工作寄存器选择位 
RS1 RS0 工作寄存器组（R0~R7） 
0 0 第 0 组（00H~07H） 
0 1 第 1 组（08H~0FH） 
1 0 第 2 组（10H~17H） 
1 1 第 3 组（18H~1FH） 
OV：溢出标志位。 
F1：用户标志位 1。 
P：奇偶校验标志位。 
 
可位寻址区的地址从 20H ~ 2FH 共 16 个字节单元。20H~2FH 单元既可像普通 RAM 单元一样按字节存
取，也可以对单元中的任何一位单独存取，共 128位，所对应的逻辑位地址范围是 00H~7FH。位地址范围是
00H~7FH，内部 RAM 低 128 字节的地址也是 00H~7FH，从外表看，二者地址是一样的，实际上二者具有本
质的区别；位地址指向的是一个位，而字节地址指向的是一个字节单元，在程序中使用不同的指令区分。 
内部 RAM 中的 30H~FFH 单元是用户 RAM 和堆栈区。一个 8 位的堆栈指针(SP)，用于指向堆栈区。单
片机复位后，堆栈指针 SP为 07H，指向了工作寄存器组 0 中的 R7，因此，用户初始化程序都应对SP设置初
值，一般设置在 80H以后的单元为宜。 
堆栈指针是一个 8 位专用寄存器。它指示出堆栈顶部在内部 RAM 块中的位置。系统复位后，SP 初始化
位 07H，使得堆栈事实上由 08H单元开始，考虑 08H~1FH 单元分别属于工作寄存器组 1~3，若在程序设计中
用到这些区，则最好把 SP值改变为 80H或更大的值为宜。STC8系列单片机的堆栈是向上生长的，即将数据
压入堆栈后，SP 内容增大。

===== 印刷页 836（PDF 页 873）=====
STC8H系列技术手册  官网: www.STCAI.com   车规 MCU设计公司   【AI自动编程 / 查错 选型 助手】: help.stcaimcu.com   选型: 139 2280 5190 
深圳国芯人工智能有限公司 分销商电话: 0513-89896509 / 55012928 / 55012929 去纯技术交流论坛:www.STCAIMCU.com - 836 - 
10.2.3 内部扩展 RAM，XRAM，XDATA 
 STC8H系列单片机片内除了集成 256 字节的内部 RAM外，还集成了内部的扩展 RAM。访问内部扩展
RAM 的方法和传统 8051 单片机访问外部扩展 RAM 的方法相同，但是不影响 P0 口、P2 口、以及 RD、WR
和 ALE等端口上的信号。 
在汇编语言中，内部扩展 RAM通过 MOVX 指令访问， 
MOVX A,@DPTR 
MOVX @DPTR,A 
MOVX A,@Ri 
MOVX @Ri,A 
在 C语言中，可使用 xdata声明存储类型即可。如： 
unsigned char xdata i; 
注：pdata即为 xdata的低 256字节，用 MOVX @Ri,A 和 MOVX A,@Ri进行访问。但读写 pdata类型的
变量比 xdata类型要慢，所有建议用户代码中均统一使用 xdata在扩展 RAM中声明变量。 
单片机内部扩展 RAM是否可以访问，受辅助寄存器 AUXR中的 EXTRAM位控制。 
 
 
10.2.4 辅助寄存器（AUXR） 
符号 地址 B7 B6 B5 B4 B3 B2 B1 B0 
AUXR 8EH T0x12 T1x12 UART_M0x6 T2R T2_C/T T2x12 EXTRAM S1ST2 
EXTRAM：扩展 RAM访问控制 
0：访问内部扩展 RAM。 
1：内部扩展 RAM被禁用。

<!-- 摘录 PDF 1183..1186（印刷页 1146..1149）：第 16 章 定时器：模式 0 = 16 位自动重装、AUXR 的 T0x12 / 重装数公式 p.1146-1149 -->

===== 印刷页 1146（PDF 页 1183）=====
STC8H系列技术手册  官网: www.STCAI.com   车规 MCU设计公司   【AI自动编程 / 查错 选型 助手】: help.stcaimcu.com   选型: 139 2280 5190 
深圳国芯人工智能有限公司 分销商电话: 0513-89896509 / 55012928 / 55012929 去纯技术交流论坛:www.STCAIMCU.com - 1146 - 
16 定时器/计数器 
 
产品线 定时器 
T0 T1 T2 T3 T4 T11 
STC8H1K08 系列 ●16 ●16 ●24    
STC8H1K28 系列 ●16 ●16 ●24 ●24 ●24  
STC8H3K64S4 系列 ●16 ●16 ●24 ●24 ●24  
STC8H3K64S2 系列 ●16 ●16 ●24 ●24 ●24  
STC8H8K64U 系列 ●16 ●16 ●24 ●24 ●24  
STC8H4K64TL 系列 ●16 ●16 ●24 ●24 ●24  
STC8H4K64TLCD系列 ●16 ●16 ●24 ●24 ●24  
STC8H1K08T 系列 ●16 ●16 ●24    
STC8H2K12U-A/B系列 ●24 ●24 ●24   ●24 
STC8H2K32U 系列 ●24 ●24 ●24 ●24 ●24 ●24 
STC8G1K08-SOP8 系列 ●16 ●16     
STC8G1K08A-SOP8 系列 ●16 ●16     
●16：定时器支持 16位模式 
●24：定时器支持 24位模式（8位预分频+16 位定时） 
 
STC8H 系列单片机内部设置了 5 个 16 位定时器/计数器：T0、T1、T2、T3 和 T4，它们都具有计数
方式和定时方式两种工作方式。 
➢ 对定时器/计数器 T0 和 T1，用它们在特殊功能寄存器 TMOD 中相对应的控制位 C/T来选择 T0
或 T1 为定时器还是计数器。 
➢ 对定时器/计数器 T2， 用特殊功能寄存器AUXR中的控制位 T2_C/T 来选择 T2 为定时器还是计
数器。 
➢ 对定时器/计数器 T3，用特殊功能寄存器 T4T3M 中的控制位 T3_C/T 来选择 T3 为定时器还是
计数器。 
➢ 对定时器/计数器 T4，用特殊功能寄存器 T4T3M 中的控制位 T4_C/T 来选择 T4 为定时器还是
计数器。 
定时器/计数器的核心部件是一个加法计数器，其本质是对脉冲进行计数。只是计数脉冲来源不同： 
➢ 如果计数脉冲来自系统时钟，则为定时方式，此时定时器/计数器每 12 个时钟或者每 1 个时钟
得到一个计数脉冲，计数值加 1； 
➢ 如果计数脉冲来自单片机外部引脚，则为计数方式，每来一个脉冲加 1。 
当定时器/计数器 T0、T1 及 T2 工作在定时模式时，特殊功能寄存器 AUXR 中的 T0x12、T1x12 和
T2x12 分别决定是系统时钟/12 还是系统时钟/1（不分频）后让 T0、T1和 T2 进行计数。 
当定时器/计数器 T3 和 T4工作在定时模式时， 特殊功能寄存器T4T3M 中的 T3x12 和 T4x12 分别决
定是系统时钟/12 还是系统时钟/1（不分频）后让 T3 和 T4进行计数。 
当定时器/计数器工作在计数模式时，对外部脉冲计数不分频。 
定时器/计数器 0 有 4 种工作模式： 
➢ 模式 0（16位自动重装载模式）； 
➢ 模式 1（16位不可重装载模式）；

===== 印刷页 1147（PDF 页 1184）=====
STC8H系列技术手册  官网: www.STCAI.com   车规 MCU设计公司   【AI自动编程 / 查错 选型 助手】: help.stcaimcu.com   选型: 139 2280 5190 
深圳国芯人工智能有限公司 分销商电话: 0513-89896509 / 55012928 / 55012929 去纯技术交流论坛:www.STCAIMCU.com - 1147 - 
➢ 模式 2（8 位自动重装模式）； 
➢ 模式 3（不可屏蔽中断的 16 位自动重装载模式）。 
定时器/计数器 1 除模式 3 外，其他工作模式与定时器/计数器 0 相同。T1 在模式 3 时无效，停止计
数。 
定时器 T2 的工作模式固定为 16 位自动重装载模式。T2 可以当定时器使用，也可以当串口的波特
率发生器和可编程时钟输出。 
定时器 3、定时器 4 与定时器 T2 一样，它们的工作模式固定为 16 位自动重装载模式。T3/T4 可以
当定时器使用，也可以当串口的波特率发生器和可编程时钟输出。

===== 印刷页 1148（PDF 页 1185）=====
STC8H系列技术手册  官网: www.STCAI.com   车规 MCU设计公司   【AI自动编程 / 查错 选型 助手】: help.stcaimcu.com   选型: 139 2280 5190 
深圳国芯人工智能有限公司 分销商电话: 0513-89896509 / 55012928 / 55012929 去纯技术交流论坛:www.STCAIMCU.com - 1148 - 
16.1 定时器的相关寄存器 
符号 描述 地址 
位地址与符号 
复位值 
B7 B6 B5 B4 B3 B2 B1 B0 
TCON 定时器控制寄存器 88H TF1 TR1 TF0 TR0 IE1 IT1 IE0 IT0 0000,0000 
TMOD 定时器模式寄存器 89H T1_GATE T1_C/T T1_M1 T1_M0 T0_GATE T0_C/T T0_M1 T0_M0 0000,0000 
TL0 定时器 0低 8 位寄存器 8AH  0000,0000 
TL1 定时器 1低 8 位寄存器 8BH  0000,0000 
TH0 定时器 0高 8 位寄存器 8CH  0000,0000 
TH1 定时器 1高 8 位寄存器 8DH  0000,0000 
AUXR 辅助寄存器 1 8EH T0x12 T1x12 UART_M0x6 T2R T2_C/T T2x12 EXTRAM S1ST2 0000,0001 
INTCLKO 中断与时钟输出控制寄存器 8FH - EX4 EX3 EX2 - T2CLKO T1CLKO T0CLKO x000,x000 
WKTCL 掉电唤醒定时器低字节 AAH  1111,1111 
WKTCH 掉电唤醒定时器高字节 ABH WKTEN  0111,1111 
T4T3M 定时器 4/3 控制寄存器 D1H T4R T4_C/T T4x12 T4CLKO T3R T3_C/T T3x12 T3CLKO 0000,0000 
T4H 定时器 4高字节 D2H  0000,0000 
T4L 定时器 4低字节 D3H  0000,0000 
T3H 定时器 3高字节 D4H  0000,0000 
T3L 定时器 3低字节 D5H  0000,0000 
T2H 定时器 2高字节 D6H  0000,0000 
T2L 定时器 2低字节 D7H  0000,0000 
 
符号 描述 地址 
位地址与符号 
复位值 
B7 B6 B5 B4 B3 B2 B1 B0 
TM0PS 定时器 0时钟预分频寄存器 FEA0H  0000,0000 
TM1PS 定时器 1时钟预分频寄存器 FEA1H  0000,0000 
TM2PS 定时器 2时钟预分频寄存器 FEA2H  0000,0000 
TM3PS 定时器 3时钟预分频寄存器 FEA3H  0000,0000 
TM4PS 定时器 4时钟预分频寄存器 FEA4H  0000,0000 
T11CR 定时器 T11控制寄存器 FE78H T11R T11_C/T T11CLKO T11x12 T11CS[1:0] ET11I T11IF 0000,0000 
T11PS 定时器 T11时钟预分频寄存器 FE79H  0000,0000 
T11H 定时器 T11高字节 FE7AH  0000,0000 
T11L 定时器 T11低字节 FE7BH  0000,0000

===== 印刷页 1149（PDF 页 1186）=====
STC8H系列技术手册  官网: www.STCAI.com   车规 MCU设计公司   【AI自动编程 / 查错 选型 助手】: help.stcaimcu.com   选型: 139 2280 5190 
深圳国芯人工智能有限公司 分销商电话: 0513-89896509 / 55012928 / 55012929 去纯技术交流论坛:www.STCAIMCU.com - 1149 - 
16.2 定时器 0/1 
16.2.1 定时器 0/1 控制寄存器（TCON） 
符号 地址 B7 B6 B5 B4 B3 B2 B1 B0 
TCON 88H TF1 TR1 TF0 TR0 IE1 IT1 IE0 IT0 
TF1：T1溢出中断标志。T1被允许计数以后，从初值开始加1计数。当产生溢出时由硬件将TF1位置
“1”，并向CPU请求中断，一直保持到CPU响应中断时，才由硬件清“0”（也可由查询软件清
“0”）。 
TR1：定时器T1的运行控制位。该位由软件置位和清零。当GATE（TMOD.7）=0，TR1=1时就允许T1
开始计数，TR1=0时禁止T1计数。当GATE（TMOD.7）=1，TR1=1且INT1输入高电平时，才允
许T1计数。 
TF0：T0溢出中断标志。T0被允许计数以后，从初值开始加1计数，当产生溢出时，由硬件置“1”
TF0，向CPU请求中断，一直保持CPU响应该中断时，才由硬件清0（也可由查询软件清0）。 
TR0：定时器T0的运行控制位。该位由软件置位和清零。当GATE（TMOD.3）=0，TR0=1时就允许T0
开始计数，TR0=0时禁止T0计数。当GATE（TMOD.3）=1，TR0=1且INT0输入高电平时，才允
许T0计数，TR0=0时禁止T0计数。 
IE1：外部中断1请求源（INT1/P3.3）标志。IE1=1，外部中断向CPU请求中断，当CPU响应该中断时由
硬件清“0”IE1。 
IT1：外部中断源1触发控制位。IT1=0，上升沿或下降沿均可触发外部中断1。IT1=1，外部中断1程控为
下降沿触发方式。 
IE0：外部中断0请求源（INT0/P3.2）标志。IE0=1外部中断0向CPU请求中断，当CPU响应外部中断
时，由硬件清“0”IE0（边沿触发方式）。 
IT0：外部中断源0触发控制位。IT0=0，上升沿或下降沿均可触发外部中断0。IT0=1，外部中断0程控为
下降沿触发方式。

<!-- 摘录 PDF 1303..1305（印刷页 1266..1268）：第 18 章 串口：S2CON 位图、串口 1 功能脚 P3.0/P3.1 p.1266-1268 -->

===== 印刷页 1266（PDF 页 1303）=====
STC8H系列技术手册  官网: www.STCAI.com   车规 MCU设计公司   【AI自动编程 / 查错 选型 助手】: help.stcaimcu.com   选型: 139 2280 5190 
深圳国芯人工智能有限公司 分销商电话: 0513-89896509 / 55012928 / 55012929 去纯技术交流论坛:www.STCAIMCU.com - 1266 - 
18 串口通信，可省电模式唤醒，可实现 LIN 
 
产品线 
串口数量 
硬件 
奇偶 
校验 
接收 
超时 
中断 
串口 1 串口 2 串口 3 串口 4   
STC8H1K08 系列 ● ●     
STC8H1K28 系列 ● ●     
STC8H3K64S4 系列 ● ● ● ●   
STC8H3K64S2 系列 ● ●     
STC8H8K64U 系列 ● ● ● ●   
STC8H4K64TL 系列 ● ● ● ●   
STC8H4K64TLCD系列 ● ● ● ●   
STC8H1K08T 系列 ● ●     
STC8H2K12U-A系列 ● ●    ● 
STC8H2K12U-B系列 ● ●   ● ● 
STC8H2K32U 系列 ● ●   ● ● 
STC8G1K08-SOP8 系列 ●      
STC8G1K08A-SOP8 系列 ●      
 
STC8H 系列单片机具有 4 个全双工异步串行通信接口。每个串行口由2 个数据缓冲器、一个移位寄
存器、一个串行控制寄存器和一个波特率发生器等组成。每个串行口的数据缓冲器由 2 个互相独立的接
收、发送缓冲器构成，可以同时发送和接收数据。 
STC8 系列单片机的串口 1 有 4 种工作方式，其中两种方式的波特率是可变的，另两种是固定的，
以供不同应用场合选用。串口 2/串口 3/串口 4 都只有两种工作方式，这两种方式的波特率都是可变的。
用户可用软件设置不同的波特率和选择不同的工作方式。 主机可通过查询或中断方式对接收/发送进行程
序处理，使用十分灵活。 
串口 1、串口 2、串口 3、串口 4 的通讯口均可以通过功能管脚的切换功能切换到多组端口，从而可
以将一个通讯口分时复用为多个通讯口。

===== 印刷页 1267（PDF 页 1304）=====
STC8H系列技术手册  官网: www.STCAI.com   车规 MCU设计公司   【AI自动编程 / 查错 选型 助手】: help.stcaimcu.com   选型: 139 2280 5190 
深圳国芯人工智能有限公司 分销商电话: 0513-89896509 / 55012928 / 55012929 去纯技术交流论坛:www.STCAIMCU.com - 1267 - 
18.1 串口功能脚切换 
符号 地址 B7 B6 B5 B4 B3 B2 B1 B0 
P_SW1 A2H S1_S[1:0] - - SPI_S[1:0] 0 - 
P_SW2 BAH EAXFR - I2C_S[1:0] CMPO_S S4_S S3_S S2_S 
S1_S[1:0]：串口 1 功能脚选择位 
S1_S[1:0] RxD TxD 
00 P3.0 P3.1 
01 P3.6 P3.7 
10 P1.6 P1.7 
11 P4.3 P4.4 
S4_S：串口 4 功能脚选择位 
S4_S RxD4 TxD4 
0 P0.2 P0.3 
1 P5.2 P5.3 
S3_S：串口 3 功能脚选择位 
S3_S RxD3 TxD3 
0 P0.0 P0.1 
1 P5.0 P5.1 
S2_S：串口 2 功能脚选择位 
S2_S RxD2 TxD2 
0 P1.0 P1.1 
1 P4.6 P4.7

===== 印刷页 1268（PDF 页 1305）=====
STC8H系列技术手册  官网: www.STCAI.com   车规 MCU设计公司   【AI自动编程 / 查错 选型 助手】: help.stcaimcu.com   选型: 139 2280 5190 
深圳国芯人工智能有限公司 分销商电话: 0513-89896509 / 55012928 / 55012929 去纯技术交流论坛:www.STCAIMCU.com - 1268 - 
18.2 串口相关寄存器 
符号 描述 地址 
位地址与符号 
复位值 
B7 B6 B5 B4 B3 B2 B1 B0 
SCON 串口 1 控制寄存器 98H SM0/FE SM1 SM2 REN TB8 RB8 TI RI 0000,0000 
SBUF 串口 1 数据寄存器 99H  0000,0000 
S2CON 串口 2 控制寄存器 9AH S2SM0 - S2SM2 S2REN S2TB8 S2RB8 S2TI S2RI 0100,0000 
S2BUF 串口 2 数据寄存器 9BH  0000,0000 
S3CON 串口 3 控制寄存器 ACH S3SM0 S3ST3 S3SM2 S3REN S3TB8 S3RB8 S3TI S3RI 0000,0000 
S3BUF 串口 3 数据寄存器 ADH  0000,0000 
S4CON 串口 4 控制寄存器 84H S4SM0 S4ST4 S4SM2 S4REN S4TB8 S4RB8 S4TI S4RI 0000,0000 
S4BUF 串口 4 数据寄存器 85H  0000,0000 
PCON 电源控制寄存器 87H SMOD SMOD0 LVDF POF GF1 GF0 PD IDL 0011,0000 
AUXR 辅助寄存器 1 8EH T0x12 T1x12 UART_M0x6 T2R T2_C/T T2x12 EXTRAM S1ST2 0000,0001 
SADDR 串口 1 从机地址寄存器 A9H  0000,0000 
SADEN 串口 1 从机地址屏蔽寄存器 B9H  0000,0000 
 
符号 描述 地址 
位地址与符号 
复位值 
B7 B6 B5 B4 B3 B2 B1 B0 
UR1TOCR 串口 1 接收超时控制寄存器 FD70H ENTO ENTOI SCALE - - - - - 000x,xxxx 
UR1TOSR 串口 1 接收超时状态寄存器 FD71H CTOIF - - - - - - TOIF 0xxx,xxx0 
UR1TOTH 串口 1 接收超时长度寄存器 FD72H TM[15:8] 0000,0000 
UR1TOTL 串口 1 接收超时长度寄存器 FD73H TM[7:0] 0000,0000 
UR2TOCR 串口 2 接收超时控制寄存器 FD74H ENTO ENTOI SCALE - - - - - 000x,xxxx 
UR2TOSR 串口 2 接收超时状态寄存器 FD75H CTOIF - - - - - - TOIF 0xxx,xxx0 
UR2TOTH 串口 2 接收超时长度寄存器 FD76H TM[15:8] 0000,0000 
UR2TOTL 串口 2 接收超时长度寄存器 FD77H TM[7:0] 0000,0000 
UR1TOTE 串口 1 接收超时长度寄存器 FD88H TM[23:16] 0000,0000 
UR2TOTE 串口 2 接收超时长度寄存器 FD89H TM[23:16] 0000,0000 
USARTCR2 串口 1 控制寄存器 2 FDC1H - - - - - PCEN PS PE xxxx,x000 
USART2CR2 串口 2 控制寄存器 2 FDC9H - - - - - PCEN PS PE xxxx,x000

<!-- 摘录 PDF 2060..2076（印刷页 2023..2039）：附录 DD STC8H 系列头文件定义（SFR 地址表）p.2023-2039 -->

===== 印刷页 2023（PDF 页 2060）=====
STC8H系列技术手册  官网: www.STCAI.com   车规 MCU设计公司   【AI自动编程 / 查错 选型 助手】: help.stcaimcu.com   选型: 139 2280 5190 
深圳国芯人工智能有限公司 分销商电话: 0513-89896509 / 55012928 / 55012929 去纯技术交流论坛:www.STCAIMCU.com - 2023 - 
附录DD STC8H 系列头文件定义 
 
#ifndef __STC8H_H__ 
#define __STC8H_H__ 
 
///////////////////////////////////////////////// 
 
//包含本头文件后,不用另外再包含"REG51.H" 
 
sfr P0 = 0x80; 
sbit P00 = P0^0; 
sbit P01 = P0^1; 
sbit P02 = P0^2; 
sbit P03 = P0^3; 
sbit P04 = P0^4; 
sbit P05 = P0^5; 
sbit P06 = P0^6; 
sbit P07 = P0^7; 
sfr SP = 0x81; 
sfr DPL = 0x82; 
sfr DPH = 0x83; 
sfr S4CON = 0x84; 
sfr S4BUF = 0x85; 
sfr PCON = 0x87; 
sfr TCON = 0x88; 
sbit TF1 = TCON^7; 
sbit TR1 = TCON^6; 
sbit TF0 = TCON^5; 
sbit TR0 = TCON^4; 
sbit IE1 = TCON^3; 
sbit IT1 = TCON^2; 
sbit IE0 = TCON^1; 
sbit IT0 = TCON^0; 
sfr TMOD = 0x89; 
sfr TL0 = 0x8a; 
sfr TL1 = 0x8b; 
sfr TH0 = 0x8c; 
sfr TH1 = 0x8d; 
sfr AUXR = 0x8e; 
sfr INTCLKO = 0x8f; 
sfr P1 = 0x90; 
sbit P10 = P1^0; 
sbit P11 = P1^1; 
sbit P12 = P1^2;

===== 印刷页 2024（PDF 页 2061）=====
STC8H系列技术手册  官网: www.STCAI.com   车规 MCU设计公司   【AI自动编程 / 查错 选型 助手】: help.stcaimcu.com   选型: 139 2280 5190 
深圳国芯人工智能有限公司 分销商电话: 0513-89896509 / 55012928 / 55012929 去纯技术交流论坛:www.STCAIMCU.com - 2024 - 
sbit P13 = P1^3; 
sbit P14 = P1^4; 
sbit P15 = P1^5; 
sbit P16 = P1^6; 
sbit P17 = P1^7; 
sfr P1M1 = 0x91; 
sfr P1M0 = 0x92; 
sfr P0M1 = 0x93; 
sfr P0M0 = 0x94; 
sfr P2M1 = 0x95; 
sfr P2M0 = 0x96; 
sfr SCON = 0x98; 
sbit SM0 = SCON^7; 
sbit SM1 = SCON^6; 
sbit SM2 = SCON^5; 
sbit REN = SCON^4; 
sbit TB8 = SCON^3; 
sbit RB8 = SCON^2; 
sbit TI = SCON^1; 
sbit RI = SCON^0; 
sfr SBUF = 0x99; 
sfr S2CON = 0x9a; 
sfr S2BUF = 0x9b; 
sfr IRCBAND = 0x9d; 
sfr IRTRIM = 0x9f; 
sfr P2 = 0xa0; 
sbit P20 = P2^0; 
sbit P21 = P2^1; 
sbit P22 = P2^2; 
sbit P23 = P2^3; 
sbit P24 = P2^4; 
sbit P25 = P2^5; 
sbit P26 = P2^6; 
sbit P27 = P2^7; 
sfr P_SW1 = 0xa2; 
sfr IE = 0xa8; 
sbit EA = IE^7; 
sbit ELVD = IE^6; 
sbit EADC = IE^5; 
sbit ES = IE^4; 
sbit ET1 = IE^3; 
sbit EX1 = IE^2; 
sbit ET0 = IE^1; 
sbit EX0 = IE^0; 
sfr SADDR = 0xa9; 
sfr WKTCL = 0xaa;

===== 印刷页 2025（PDF 页 2062）=====
STC8H系列技术手册  官网: www.STCAI.com   车规 MCU设计公司   【AI自动编程 / 查错 选型 助手】: help.stcaimcu.com   选型: 139 2280 5190 
深圳国芯人工智能有限公司 分销商电话: 0513-89896509 / 55012928 / 55012929 去纯技术交流论坛:www.STCAIMCU.com - 2025 - 
sfr WKTCH = 0xab; 
sfr S3CON = 0xac; 
sfr S3BUF = 0xad; 
sfr TA = 0xae; 
sfr IE2 = 0xaf; 
sfr P3 = 0xb0; 
sbit P30 = P3^0; 
sbit P31 = P3^1; 
sbit P32 = P3^2; 
sbit P33 = P3^3; 
sbit P34 = P3^4; 
sbit P35 = P3^5; 
sbit P36 = P3^6; 
sbit P37 = P3^7; 
sfr P3M1 = 0xb1; 
sfr P3M0 = 0xb2; 
sfr P4M1 = 0xb3; 
sfr P4M0 = 0xb4; 
sfr IP2 = 0xb5; 
sfr IP2H = 0xb6; 
sfr IPH = 0xb7; 
sfr IP = 0xb8; 
sbit PPCA = IP^7; 
sbit PLVD = IP^6; 
sbit PADC = IP^5; 
sbit PS = IP^4; 
sbit PT1 = IP^3; 
sbit PX1 = IP^2; 
sbit PT0 = IP^1; 
sbit PX0 = IP^0; 
sfr SADEN = 0xb9; 
sfr P_SW2 = 0xba; 
sfr ADC_CONTR = 0xbc; 
sfr ADC_RES = 0xbd; 
sfr ADC_RESL = 0xbe; 
sfr P4 = 0xc0; 
sbit P40 = P4^0; 
sbit P41 = P4^1; 
sbit P42 = P4^2; 
sbit P43 = P4^3; 
sbit P44 = P4^4; 
sbit P45 = P4^5; 
sbit P46 = P4^6; 
sbit P47 = P4^7; 
sfr WDT_CONTR = 0xc1; 
sfr IAP_DATA = 0xc2;

===== 印刷页 2026（PDF 页 2063）=====
STC8H系列技术手册  官网: www.STCAI.com   车规 MCU设计公司   【AI自动编程 / 查错 选型 助手】: help.stcaimcu.com   选型: 139 2280 5190 
深圳国芯人工智能有限公司 分销商电话: 0513-89896509 / 55012928 / 55012929 去纯技术交流论坛:www.STCAIMCU.com - 2026 - 
sfr IAP_ADDRH = 0xc3; 
sfr IAP_ADDRL = 0xc4; 
sfr IAP_CMD = 0xc5; 
sfr IAP_TRIG = 0xc6; 
sfr IAP_CONTR = 0xc7; 
sfr P5 = 0xc8; 
sbit P50 = P5^0; 
sbit P51 = P5^1; 
sbit P52 = P5^2; 
sbit P53 = P5^3; 
sbit P54 = P5^4; 
sbit P55 = P5^5; 
sbit P56 = P5^6; 
sbit P57 = P5^7; 
sfr P5M1 = 0xc9; 
sfr P5M0 = 0xca; 
sfr P6M1 = 0xcb; 
sfr P6M0 = 0xcc; 
sfr SPSTAT = 0xcd; 
sfr SPCTL = 0xce; 
sfr SPDAT = 0xcf; 
sfr PSW = 0xd0; 
sbit CY = PSW^7; 
sbit AC = PSW^6; 
sbit F0 = PSW^5; 
sbit RS1 = PSW^4; 
sbit RS0 = PSW^3; 
sbit OV = PSW^2; 
sbit F1 = PSW^1; 
sbit P = PSW^0; 
sfr T4T3M = 0xd1; 
sfr T4H = 0xd2; 
sfr T4L = 0xd3; 
sfr T3H = 0xd4; 
sfr T3L = 0xd5; 
sfr T2H = 0xd6; 
sfr T2L = 0xd7; 
sfr USBCLK = 0xdc; 
sfr PLLCR = 0xdc; 
sfr ADCCFG = 0xde; 
sfr IP3 = 0xdf; 
sfr ACC = 0xe0; 
sfr P7M1 = 0xe1; 
sfr P7M0 = 0xe2; 
sfr DPS = 0xe3; 
sfr DPL1 = 0xe4;

===== 印刷页 2027（PDF 页 2064）=====
STC8H系列技术手册  官网: www.STCAI.com   车规 MCU设计公司   【AI自动编程 / 查错 选型 助手】: help.stcaimcu.com   选型: 139 2280 5190 
深圳国芯人工智能有限公司 分销商电话: 0513-89896509 / 55012928 / 55012929 去纯技术交流论坛:www.STCAIMCU.com - 2027 - 
sfr DPH1 = 0xe5; 
sfr CMPCR1 = 0xe6; 
sfr CMPCR2 = 0xe7; 
sfr P6 = 0xe8; 
sbit P60 = P6^0; 
sbit P61 = P6^1; 
sbit P62 = P6^2; 
sbit P63 = P6^3; 
sbit P64 = P6^4; 
sbit P65 = P6^5; 
sbit P66 = P6^6; 
sbit P67 = P6^7; 
sfr USBDAT = 0xec; 
sfr IP3H = 0xee; 
sfr AUXINTIF = 0xef; 
sfr B = 0xf0; 
sfr USBCON = 0xf4; 
sfr IAP_TPS = 0xf5; 
sfr P7 = 0xf8; 
sbit P70 = P7^0; 
sbit P71 = P7^1; 
sbit P72 = P7^2; 
sbit P73 = P7^3; 
sbit P74 = P7^4; 
sbit P75 = P7^5; 
sbit P76 = P7^6; 
sbit P77 = P7^7; 
sfr USBADR = 0xfc; 
sfr RSTCFG = 0xff; 
 
//如下特殊功能寄存器位于扩展 RAM区域 
//访问这些寄存器,需先将 P_SW2 的 BIT7 设置为 1,才可正常读写 
 
///////////////////////////////////////////////// 
//FF00H-FFFFH 
///////////////////////////////////////////////// 
 
 
 
///////////////////////////////////////////////// 
//FE00H-FEFFH 
///////////////////////////////////////////////// 
 
#define CLKSEL (*(unsigned char volatile xdata *)0xfe00) 
#define CLKDIV (*(unsigned char volatile xdata *)0xfe01) 
#define HIRCCR (*(unsigned char volatile xdata *)0xfe02)

===== 印刷页 2028（PDF 页 2065）=====
STC8H系列技术手册  官网: www.STCAI.com   车规 MCU设计公司   【AI自动编程 / 查错 选型 助手】: help.stcaimcu.com   选型: 139 2280 5190 
深圳国芯人工智能有限公司 分销商电话: 0513-89896509 / 55012928 / 55012929 去纯技术交流论坛:www.STCAIMCU.com - 2028 - 
#define XOSCCR (*(unsigned char volatile xdata *)0xfe03) 
#define IRC32KCR (*(unsigned char volatile xdata *)0xfe04) 
#define MCLKOCR (*(unsigned char volatile xdata *)0xfe05) 
#define IRCDB (*(unsigned char volatile xdata *)0xfe06) 
#define X32KCR (*(unsigned char volatile xdata *)0xfe08) 
#define HSCLKDIV (*(unsigned char volatile xdata *)0xfe0b) 
 
#define P0PU (*(unsigned char volatile xdata *)0xfe10) 
#define P1PU (*(unsigned char volatile xdata *)0xfe11) 
#define P2PU (*(unsigned char volatile xdata *)0xfe12) 
#define P3PU (*(unsigned char volatile xdata *)0xfe13) 
#define P4PU (*(unsigned char volatile xdata *)0xfe14) 
#define P5PU (*(unsigned char volatile xdata *)0xfe15) 
#define P6PU (*(unsigned char volatile xdata *)0xfe16) 
#define P7PU (*(unsigned char volatile xdata *)0xfe17) 
#define P0NCS (*(unsigned char volatile xdata *)0xfe18) 
#define P1NCS (*(unsigned char volatile xdata *)0xfe19) 
#define P2NCS (*(unsigned char volatile xdata *)0xfe1a) 
#define P3NCS (*(unsigned char volatile xdata *)0xfe1b) 
#define P4NCS (*(unsigned char volatile xdata *)0xfe1c) 
#define P5NCS (*(unsigned char volatile xdata *)0xfe1d) 
#define P6NCS (*(unsigned char volatile xdata *)0xfe1e) 
#define P7NCS (*(unsigned char volatile xdata *)0xfe1f) 
#define P0SR (*(unsigned char volatile xdata *)0xfe20) 
#define P1SR (*(unsigned char volatile xdata *)0xfe21) 
#define P2SR (*(unsigned char volatile xdata *)0xfe22) 
#define P3SR (*(unsigned char volatile xdata *)0xfe23) 
#define P4SR (*(unsigned char volatile xdata *)0xfe24) 
#define P5SR (*(unsigned char volatile xdata *)0xfe25) 
#define P6SR (*(unsigned char volatile xdata *)0xfe26) 
#define P7SR (*(unsigned char volatile xdata *)0xfe27) 
#define P0DR (*(unsigned char volatile xdata *)0xfe28) 
#define P1DR (*(unsigned char volatile xdata *)0xfe29) 
#define P2DR (*(unsigned char volatile xdata *)0xfe2a) 
#define P3DR (*(unsigned char volatile xdata *)0xfe2b) 
#define P4DR (*(unsigned char volatile xdata *)0xfe2c) 
#define P5DR (*(unsigned char volatile xdata *)0xfe2d) 
#define P6DR (*(unsigned char volatile xdata *)0xfe2e) 
#define P7DR (*(unsigned char volatile xdata *)0xfe2f) 
#define P0IE (*(unsigned char volatile xdata *)0xfe30) 
#define P1IE (*(unsigned char volatile xdata *)0xfe31) 
#define P2IE (*(unsigned char volatile xdata *)0xfe32) 
#define P3IE (*(unsigned char volatile xdata *)0xfe33) 
#define P4IE (*(unsigned char volatile xdata *)0xfe34) 
#define P5IE (*(unsigned char volatile xdata *)0xfe35) 
#define P6IE (*(unsigned char volatile xdata *)0xfe36)

===== 印刷页 2029（PDF 页 2066）=====
STC8H系列技术手册  官网: www.STCAI.com   车规 MCU设计公司   【AI自动编程 / 查错 选型 助手】: help.stcaimcu.com   选型: 139 2280 5190 
深圳国芯人工智能有限公司 分销商电话: 0513-89896509 / 55012928 / 55012929 去纯技术交流论坛:www.STCAIMCU.com - 2029 - 
#define P7IE (*(unsigned char volatile xdata *)0xfe37) 
 
#define LCMIFCFG (*(unsigned char volatile xdata *)0xfe50) 
#define LCMIFCFG2 (*(unsigned char volatile xdata *)0xfe51) 
#define LCMIFCR (*(unsigned char volatile xdata *)0xfe52) 
#define LCMIFSTA (*(unsigned char volatile xdata *)0xfe53) 
#define LCMIFDATL (*(unsigned char volatile xdata *)0xfe54) 
#define LCMIFDATH (*(unsigned char volatile xdata *)0xfe55) 
 
#define RTCCR (*(unsigned char volatile xdata *)0xfe60) 
#define RTCCFG (*(unsigned char volatile xdata *)0xfe61) 
#define RTCIEN (*(unsigned char volatile xdata *)0xfe62) 
#define RTCIF (*(unsigned char volatile xdata *)0xfe63) 
#define ALAHOUR (*(unsigned char volatile xdata *)0xfe64) 
#define ALAMIN (*(unsigned char volatile xdata *)0xfe65) 
#define ALASEC (*(unsigned char volatile xdata *)0xfe66) 
#define ALASSEC (*(unsigned char volatile xdata *)0xfe67) 
#define INIYEAR (*(unsigned char volatile xdata *)0xfe68) 
#define INIMONTH (*(unsigned char volatile xdata *)0xfe69) 
#define INIDAY (*(unsigned char volatile xdata *)0xfe6a) 
#define INIHOUR (*(unsigned char volatile xdata *)0xfe6b) 
#define INIMIN (*(unsigned char volatile xdata *)0xfe6c) 
#define INISEC (*(unsigned char volatile xdata *)0xfe6d) 
#define INISSEC (*(unsigned char volatile xdata *)0xfe6e) 
#define RTCYEAR (*(unsigned char volatile xdata *)0xfe70) 
#define RTCMONTH (*(unsigned char volatile xdata *)0xfe71) 
#define RTCDAY (*(unsigned char volatile xdata *)0xfe72) 
#define RTCHOUR (*(unsigned char volatile xdata *)0xfe73) 
#define RTCMIN (*(unsigned char volatile xdata *)0xfe74) 
#define RTCSEC (*(unsigned char volatile xdata *)0xfe75) 
#define RTCSSEC (*(unsigned char volatile xdata *)0xfe76) 
 
#define I2CCFG (*(unsigned char volatile xdata *)0xfe80) 
#define I2CMSCR (*(unsigned char volatile xdata *)0xfe81) 
#define I2CMSST (*(unsigned char volatile xdata *)0xfe82) 
#define I2CSLCR (*(unsigned char volatile xdata *)0xfe83) 
#define I2CSLST (*(unsigned char volatile xdata *)0xfe84) 
#define I2CSLADR (*(unsigned char volatile xdata *)0xfe85) 
#define I2CTXD (*(unsigned char volatile xdata *)0xfe86) 
#define I2CRXD (*(unsigned char volatile xdata *)0xfe87) 
#define I2CMSAUX (*(unsigned char volatile xdata *)0xfe88) 
#define TM2PS (*(unsigned char volatile xdata *)0xfea2) 
#define TM3PS (*(unsigned char volatile xdata *)0xfea3) 
#define TM4PS (*(unsigned char volatile xdata *)0xfea4) 
#define ADCTIM (*(unsigned char volatile xdata *)0xfea8) 
#define T3T4PIN (*(unsigned char volatile xdata *)0xfeac)

===== 印刷页 2030（PDF 页 2067）=====
STC8H系列技术手册  官网: www.STCAI.com   车规 MCU设计公司   【AI自动编程 / 查错 选型 助手】: help.stcaimcu.com   选型: 139 2280 5190 
深圳国芯人工智能有限公司 分销商电话: 0513-89896509 / 55012928 / 55012929 去纯技术交流论坛:www.STCAIMCU.com - 2030 - 
 
#define PWM1_ETRPS (*(unsigned char volatile xdata *)0xfeb0) 
#define PWM1_ENO (*(unsigned char volatile xdata *)0xfeb1) 
#define PWM1_PS (*(unsigned char volatile xdata *)0xfeb2) 
#define PWM1_IOAUX (*(unsigned char volatile xdata *)0xfeb3) 
#define PWM2_ETRPS (*(unsigned char volatile xdata *)0xfeb4) 
#define PWM2_ENO (*(unsigned char volatile xdata *)0xfeb5) 
#define PWM2_PS (*(unsigned char volatile xdata *)0xfeb6) 
#define PWM2_IOAUX (*(unsigned char volatile xdata *)0xfeb7) 
#define PWM1_CR1 (*(unsigned char volatile xdata *)0xfec0) 
#define PWM1_CR2 (*(unsigned char volatile xdata *)0xfec1) 
#define PWM1_SMCR (*(unsigned char volatile xdata *)0xfec2) 
#define PWM1_ETR (*(unsigned char volatile xdata *)0xfec3) 
#define PWM1_IER (*(unsigned char volatile xdata *)0xfec4) 
#define PWM1_SR1 (*(unsigned char volatile xdata *)0xfec5) 
#define PWM1_SR2 (*(unsigned char volatile xdata *)0xfec6) 
#define PWM1_EGR (*(unsigned char volatile xdata *)0xfec7) 
#define PWM1_CCMR1 (*(unsigned char volatile xdata *)0xfec8) 
#define PWM1_CCMR2 (*(unsigned char volatile xdata *)0xfec9) 
#define PWM1_CCMR3 (*(unsigned char volatile xdata *)0xfeca) 
#define PWM1_CCMR4 (*(unsigned char volatile xdata *)0xfecb) 
#define PWM1_CCER1 (*(unsigned char volatile xdata *)0xfecc) 
#define PWM1_CCER2 (*(unsigned char volatile xdata *)0xfecd) 
#define PWM1_CNTR (*(unsigned  int volatile xdata *)0xfece)  
#define PWM1_CNTRH (*(unsigned char volatile xdata *)0xfece) 
#define PWM1_CNTRL (*(unsigned char volatile xdata *)0xfecf) 
#define PWM1_PSCR (*(unsigned  int volatile xdata *)0xfed0)  
#define PWM1_PSCRH (*(unsigned char volatile xdata *)0xfed0) 
#define PWM1_PSCRL (*(unsigned char volatile xdata *)0xfed1) 
#define PWM1_ARR (*(unsigned  int volatile xdata *)0xfed2)  
#define PWM1_ARRH (*(unsigned char volatile xdata *)0xfed2) 
#define PWM1_ARRL (*(unsigned char volatile xdata *)0xfed3) 
#define PWM1_RCR (*(unsigned char volatile xdata *)0xfed4) 
#define PWM1_CCR1 (*(unsigned  int volatile xdata *)0xfed5)  
#define PWM1_CCR1H (*(unsigned char volatile xdata *)0xfed5) 
#define PWM1_CCR1L (*(unsigned char volatile xdata *)0xfed6) 
#define PWM1_CCR2 (*(unsigned  int volatile xdata *)0xfed7)  
#define PWM1_CCR2H (*(unsigned char volatile xdata *)0xfed7) 
#define PWM1_CCR2L (*(unsigned char volatile xdata *)0xfed8) 
#define PWM1_CCR3 (*(unsigned  int volatile xdata *)0xfed9)  
#define PWM1_CCR3H (*(unsigned char volatile xdata *)0xfed9) 
#define PWM1_CCR3L (*(unsigned char volatile xdata *)0xfeda) 
#define PWM1_CCR4 (*(unsigned  int volatile xdata *)0xfedb)  
#define PWM1_CCR4H (*(unsigned char volatile xdata *)0xfedb) 
#define PWM1_CCR4L (*(unsigned char volatile xdata *)0xfedc) 
#define PWM1_BKR (*(unsigned char volatile xdata *)0xfedd)

===== 印刷页 2031（PDF 页 2068）=====
STC8H系列技术手册  官网: www.STCAI.com   车规 MCU设计公司   【AI自动编程 / 查错 选型 助手】: help.stcaimcu.com   选型: 139 2280 5190 
深圳国芯人工智能有限公司 分销商电话: 0513-89896509 / 55012928 / 55012929 去纯技术交流论坛:www.STCAIMCU.com - 2031 - 
#define PWM1_DTR (*(unsigned char volatile xdata *)0xfede) 
#define PWM1_OISR (*(unsigned char volatile xdata *)0xfedf) 
#define PWM2_CR1 (*(unsigned char volatile xdata *)0xfee0) 
#define PWM2_CR2 (*(unsigned char volatile xdata *)0xfee1) 
#define PWM2_SMCR (*(unsigned char volatile xdata *)0xfee2) 
#define PWM2_ETR (*(unsigned char volatile xdata *)0xfee3) 
#define PWM2_IER (*(unsigned char volatile xdata *)0xfee4) 
#define PWM2_SR1 (*(unsigned char volatile xdata *)0xfee5) 
#define PWM2_SR2 (*(unsigned char volatile xdata *)0xfee6) 
#define PWM2_EGR (*(unsigned char volatile xdata *)0xfee7) 
#define PWM2_CCMR1 (*(unsigned char volatile xdata *)0xfee8) 
#define PWM2_CCMR2 (*(unsigned char volatile xdata *)0xfee9) 
#define PWM2_CCMR3 (*(unsigned char volatile xdata *)0xfeea) 
#define PWM2_CCMR4 (*(unsigned char volatile xdata *)0xfeeb) 
#define PWM2_CCER1 (*(unsigned char volatile xdata *)0xfeec) 
#define PWM2_CCER2 (*(unsigned char volatile xdata *)0xfeed) 
#define PWM2_CNTR (*(unsigned  int volatile xdata *)0xfeee)  
#define PWM2_CNTRH (*(unsigned char volatile xdata *)0xfeee) 
#define PWM2_CNTRL (*(unsigned char volatile xdata *)0xfeef) 
#define PWM2_PSCR (*(unsigned  int volatile xdata *)0xfef0)  
#define PWM2_PSCRH (*(unsigned char volatile xdata *)0xfef0) 
#define PWM2_PSCRL (*(unsigned char volatile xdata *)0xfef1) 
#define PWM2_ARR (*(unsigned  int volatile xdata *)0xfef2)  
#define PWM2_ARRH (*(unsigned char volatile xdata *)0xfef2) 
#define PWM2_ARRL (*(unsigned char volatile xdata *)0xfef3) 
#define PWM2_RCR (*(unsigned char volatile xdata *)0xfef4) 
#define PWM2_CCR1 (*(unsigned  int volatile xdata *)0xfef5)  
#define PWM2_CCR1H (*(unsigned char volatile xdata *)0xfef5) 
#define PWM2_CCR1L (*(unsigned char volatile xdata *)0xfef6) 
#define PWM2_CCR2 (*(unsigned  int volatile xdata *)0xfef7)  
#define PWM2_CCR2H (*(unsigned char volatile xdata *)0xfef7) 
#define PWM2_CCR2L (*(unsigned char volatile xdata *)0xfef8) 
#define PWM2_CCR3 (*(unsigned  int volatile xdata *)0xfef9)  
#define PWM2_CCR3H (*(unsigned char volatile xdata *)0xfef9) 
#define PWM2_CCR3L (*(unsigned char volatile xdata *)0xfefa) 
#define PWM2_CCR4 (*(unsigned  int volatile xdata *)0xfefb)  
#define PWM2_CCR4H (*(unsigned char volatile xdata *)0xfefb) 
#define PWM2_CCR4L (*(unsigned char volatile xdata *)0xfefc) 
#define PWM2_BKR (*(unsigned char volatile xdata *)0xfefd) 
#define PWM2_DTR (*(unsigned char volatile xdata *)0xfefe) 
#define PWM2_OISR (*(unsigned char volatile xdata *)0xfeff) 
 
#define PWMA_ETRPS (*(unsigned char volatile xdata *)0xfeb0) 
#define PWMA_ENO (*(unsigned char volatile xdata *)0xfeb1) 
#define PWMA_PS (*(unsigned char volatile xdata *)0xfeb2) 
#define PWMA_IOAUX (*(unsigned char volatile xdata *)0xfeb3)

===== 印刷页 2032（PDF 页 2069）=====
STC8H系列技术手册  官网: www.STCAI.com   车规 MCU设计公司   【AI自动编程 / 查错 选型 助手】: help.stcaimcu.com   选型: 139 2280 5190 
深圳国芯人工智能有限公司 分销商电话: 0513-89896509 / 55012928 / 55012929 去纯技术交流论坛:www.STCAIMCU.com - 2032 - 
#define PWMB_ETRPS (*(unsigned char volatile xdata *)0xfeb4) 
#define PWMB_ENO (*(unsigned char volatile xdata *)0xfeb5) 
#define PWMB_PS (*(unsigned char volatile xdata *)0xfeb6) 
#define PWMB_IOAUX (*(unsigned char volatile xdata *)0xfeb7) 
#define PWMA_CR1 (*(unsigned char volatile xdata *)0xfec0) 
#define PWMA_CR2 (*(unsigned char volatile xdata *)0xfec1) 
#define PWMA_SMCR (*(unsigned char volatile xdata *)0xfec2) 
#define PWMA_ETR (*(unsigned char volatile xdata *)0xfec3) 
#define PWMA_IER (*(unsigned char volatile xdata *)0xfec4) 
#define PWMA_SR1 (*(unsigned char volatile xdata *)0xfec5) 
#define PWMA_SR2 (*(unsigned char volatile xdata *)0xfec6) 
#define PWMA_EGR (*(unsigned char volatile xdata *)0xfec7) 
#define PWMA_CCMR1 (*(unsigned char volatile xdata *)0xfec8) 
#define PWMA_CCMR2 (*(unsigned char volatile xdata *)0xfec9) 
#define PWMA_CCMR3 (*(unsigned char volatile xdata *)0xfeca) 
#define PWMA_CCMR4 (*(unsigned char volatile xdata *)0xfecb) 
#define PWMA_CCER1 (*(unsigned char volatile xdata *)0xfecc) 
#define PWMA_CCER2 (*(unsigned char volatile xdata *)0xfecd) 
#define PWMA_CNTR (*(unsigned  int volatile xdata *)0xfece)  
#define PWMA_CNTRH (*(unsigned char volatile xdata *)0xfece) 
#define PWMA_CNTRL (*(unsigned char volatile xdata *)0xfecf) 
#define PWMA_PSCR (*(unsigned  int volatile xdata *)0xfed0)  
#define PWMA_PSCRH (*(unsigned char volatile xdata *)0xfed0) 
#define PWMA_PSCRL (*(unsigned char volatile xdata *)0xfed1) 
#define PWMA_ARR (*(unsigned  int volatile xdata *)0xfed2)  
#define PWMA_ARRH (*(unsigned char volatile xdata *)0xfed2) 
#define PWMA_ARRL (*(unsigned char volatile xdata *)0xfed3) 
#define PWMA_RCR (*(unsigned char volatile xdata *)0xfed4) 
#define PWMA_CCR1 (*(unsigned  int volatile xdata *)0xfed5)  
#define PWMA_CCR1H (*(unsigned char volatile xdata *)0xfed5) 
#define PWMA_CCR1L (*(unsigned char volatile xdata *)0xfed6) 
#define PWMA_CCR2 (*(unsigned  int volatile xdata *)0xfed7)  
#define PWMA_CCR2H (*(unsigned char volatile xdata *)0xfed7) 
#define PWMA_CCR2L (*(unsigned char volatile xdata *)0xfed8) 
#define PWMA_CCR3 (*(unsigned  int volatile xdata *)0xfed9)  
#define PWMA_CCR3H (*(unsigned char volatile xdata *)0xfed9) 
#define PWMA_CCR3L (*(unsigned char volatile xdata *)0xfeda) 
#define PWMA_CCR4 (*(unsigned  int volatile xdata *)0xfedb)  
#define PWMA_CCR4H (*(unsigned char volatile xdata *)0xfedb) 
#define PWMA_CCR4L (*(unsigned char volatile xdata *)0xfedc) 
#define PWMA_BKR (*(unsigned char volatile xdata *)0xfedd) 
#define PWMA_DTR (*(unsigned char volatile xdata *)0xfede) 
#define PWMA_OISR (*(unsigned char volatile xdata *)0xfedf) 
#define PWMB_CR1 (*(unsigned char volatile xdata *)0xfee0) 
#define PWMB_CR2 (*(unsigned char volatile xdata *)0xfee1) 
#define PWMB_SMCR (*(unsigned char volatile xdata *)0xfee2)

===== 印刷页 2033（PDF 页 2070）=====
STC8H系列技术手册  官网: www.STCAI.com   车规 MCU设计公司   【AI自动编程 / 查错 选型 助手】: help.stcaimcu.com   选型: 139 2280 5190 
深圳国芯人工智能有限公司 分销商电话: 0513-89896509 / 55012928 / 55012929 去纯技术交流论坛:www.STCAIMCU.com - 2033 - 
#define PWMB_ETR (*(unsigned char volatile xdata *)0xfee3) 
#define PWMB_IER (*(unsigned char volatile xdata *)0xfee4) 
#define PWMB_SR1 (*(unsigned char volatile xdata *)0xfee5) 
#define PWMB_SR2 (*(unsigned char volatile xdata *)0xfee6) 
#define PWMB_EGR (*(unsigned char volatile xdata *)0xfee7) 
#define PWMB_CCMR1 (*(unsigned char volatile xdata *)0xfee8) 
#define PWMB_CCMR2 (*(unsigned char volatile xdata *)0xfee9) 
#define PWMB_CCMR3 (*(unsigned char volatile xdata *)0xfeea) 
#define PWMB_CCMR4 (*(unsigned char volatile xdata *)0xfeeb) 
#define PWMB_CCER1 (*(unsigned char volatile xdata *)0xfeec) 
#define PWMB_CCER2 (*(unsigned char volatile xdata *)0xfeed) 
#define PWMB_CNTR (*(unsigned  int volatile xdata *)0xfeee)  
#define PWMB_CNTRH (*(unsigned char volatile xdata *)0xfeee) 
#define PWMB_CNTRL (*(unsigned char volatile xdata *)0xfeef) 
#define PWMB_PSCR (*(unsigned  int volatile xdata *)0xfef0)  
#define PWMB_PSCRH (*(unsigned char volatile xdata *)0xfef0) 
#define PWMB_PSCRL (*(unsigned char volatile xdata *)0xfef1) 
#define PWMB_ARR (*(unsigned  int volatile xdata *)0xfef2)  
#define PWMB_ARRH (*(unsigned char volatile xdata *)0xfef2) 
#define PWMB_ARRL (*(unsigned char volatile xdata *)0xfef3) 
#define PWMB_RCR (*(unsigned char volatile xdata *)0xfef4) 
#define PWMB_CCR5 (*(unsigned  int volatile xdata *)0xfef5)  
#define PWMB_CCR5H (*(unsigned char volatile xdata *)0xfef5) 
#define PWMB_CCR5L (*(unsigned char volatile xdata *)0xfef6) 
#define PWMB_CCR6 (*(unsigned  int volatile xdata *)0xfef7)  
#define PWMB_CCR6H (*(unsigned char volatile xdata *)0xfef7) 
#define PWMB_CCR6L (*(unsigned char volatile xdata *)0xfef8) 
#define PWMB_CCR7 (*(unsigned  int volatile xdata *)0xfef9)  
#define PWMB_CCR7H (*(unsigned char volatile xdata *)0xfef9) 
#define PWMB_CCR7L (*(unsigned char volatile xdata *)0xfefa) 
#define PWMB_CCR8 (*(unsigned  int volatile xdata *)0xfefb)  
#define PWMB_CCR8H (*(unsigned char volatile xdata *)0xfefb) 
#define PWMB_CCR8L (*(unsigned char volatile xdata *)0xfefc) 
#define PWMB_BKR (*(unsigned char volatile xdata *)0xfefd) 
#define PWMB_DTR (*(unsigned char volatile xdata *)0xfefe) 
#define PWMB_OISR (*(unsigned char volatile xdata *)0xfeff) 
 
///////////////////////////////////////////////// 
//FD00H-FDFFH 
///////////////////////////////////////////////// 
 
#define P0INTE (*(unsigned char volatile xdata *)0xfd00) 
#define P1INTE (*(unsigned char volatile xdata *)0xfd01) 
#define P2INTE (*(unsigned char volatile xdata *)0xfd02) 
#define P3INTE (*(unsigned char volatile xdata *)0xfd03) 
#define P4INTE (*(unsigned char volatile xdata *)0xfd04)

===== 印刷页 2034（PDF 页 2071）=====
STC8H系列技术手册  官网: www.STCAI.com   车规 MCU设计公司   【AI自动编程 / 查错 选型 助手】: help.stcaimcu.com   选型: 139 2280 5190 
深圳国芯人工智能有限公司 分销商电话: 0513-89896509 / 55012928 / 55012929 去纯技术交流论坛:www.STCAIMCU.com - 2034 - 
#define P5INTE (*(unsigned char volatile xdata *)0xfd05) 
#define P6INTE (*(unsigned char volatile xdata *)0xfd06) 
#define P7INTE (*(unsigned char volatile xdata *)0xfd07) 
#define P0INTF (*(unsigned char volatile xdata *)0xfd10) 
#define P1INTF (*(unsigned char volatile xdata *)0xfd11) 
#define P2INTF (*(unsigned char volatile xdata *)0xfd12) 
#define P3INTF (*(unsigned char volatile xdata *)0xfd13) 
#define P4INTF (*(unsigned char volatile xdata *)0xfd14) 
#define P5INTF (*(unsigned char volatile xdata *)0xfd15) 
#define P6INTF (*(unsigned char volatile xdata *)0xfd16) 
#define P7INTF (*(unsigned char volatile xdata *)0xfd17) 
#define P0IM0 (*(unsigned char volatile xdata *)0xfd20) 
#define P1IM0 (*(unsigned char volatile xdata *)0xfd21) 
#define P2IM0 (*(unsigned char volatile xdata *)0xfd22) 
#define P3IM0 (*(unsigned char volatile xdata *)0xfd23) 
#define P4IM0 (*(unsigned char volatile xdata *)0xfd24) 
#define P5IM0 (*(unsigned char volatile xdata *)0xfd25) 
#define P6IM0 (*(unsigned char volatile xdata *)0xfd26) 
#define P7IM0 (*(unsigned char volatile xdata *)0xfd27) 
#define P0IM1 (*(unsigned char volatile xdata *)0xfd30) 
#define P1IM1 (*(unsigned char volatile xdata *)0xfd31) 
#define P2IM1 (*(unsigned char volatile xdata *)0xfd32) 
#define P3IM1 (*(unsigned char volatile xdata *)0xfd33) 
#define P4IM1 (*(unsigned char volatile xdata *)0xfd34) 
#define P5IM1 (*(unsigned char volatile xdata *)0xfd35) 
#define P6IM1 (*(unsigned char volatile xdata *)0xfd36) 
#define P7IM1 (*(unsigned char volatile xdata *)0xfd37) 
#define P0WKUE (*(unsigned char volatile xdata *)0xfd40) 
#define P1WKUE (*(unsigned char volatile xdata *)0xfd41) 
#define P2WKUE (*(unsigned char volatile xdata *)0xfd42) 
#define P3WKUE (*(unsigned char volatile xdata *)0xfd43) 
#define P4WKUE (*(unsigned char volatile xdata *)0xfd44) 
#define P5WKUE (*(unsigned char volatile xdata *)0xfd45) 
#define P6WKUE (*(unsigned char volatile xdata *)0xfd46) 
#define P7WKUE (*(unsigned char volatile xdata *)0xfd47) 
#define PIN_IP (*(unsigned char volatile xdata *)0xfd60) 
#define PIN_IPH (*(unsigned char volatile xdata *)0xfd61) 
 
#define CHIPID0 (*(unsigned char volatile xdata *)0xfde0) 
#define CHIPID1 (*(unsigned char volatile xdata *)0xfde1) 
#define CHIPID2 (*(unsigned char volatile xdata *)0xfde2) 
#define CHIPID3 (*(unsigned char volatile xdata *)0xfde3) 
#define CHIPID4 (*(unsigned char volatile xdata *)0xfde4) 
#define CHIPID5 (*(unsigned char volatile xdata *)0xfde5) 
#define CHIPID6 (*(unsigned char volatile xdata *)0xfde6) 
#define CHIPID7 (*(unsigned char volatile xdata *)0xfde7)

===== 印刷页 2035（PDF 页 2072）=====
STC8H系列技术手册  官网: www.STCAI.com   车规 MCU设计公司   【AI自动编程 / 查错 选型 助手】: help.stcaimcu.com   选型: 139 2280 5190 
深圳国芯人工智能有限公司 分销商电话: 0513-89896509 / 55012928 / 55012929 去纯技术交流论坛:www.STCAIMCU.com - 2035 - 
#define CHIPID8 (*(unsigned char volatile xdata *)0xfde8) 
#define CHIPID9 (*(unsigned char volatile xdata *)0xfde9) 
#define CHIPID10 (*(unsigned char volatile xdata *)0xfdea) 
#define CHIPID11 (*(unsigned char volatile xdata *)0xfdeb) 
#define CHIPID12 (*(unsigned char volatile xdata *)0xfdec) 
#define CHIPID13 (*(unsigned char volatile xdata *)0xfded) 
#define CHIPID14 (*(unsigned char volatile xdata *)0xfdee) 
#define CHIPID15 (*(unsigned char volatile xdata *)0xfdef) 
#define CHIPID16 (*(unsigned char volatile xdata *)0xfdf0) 
#define CHIPID17 (*(unsigned char volatile xdata *)0xfdf1) 
#define CHIPID18 (*(unsigned char volatile xdata *)0xfdf2) 
#define CHIPID19 (*(unsigned char volatile xdata *)0xfdf3) 
#define CHIPID20 (*(unsigned char volatile xdata *)0xfdf4) 
#define CHIPID21 (*(unsigned char volatile xdata *)0xfdf5) 
#define CHIPID22 (*(unsigned char volatile xdata *)0xfdf6) 
#define CHIPID23 (*(unsigned char volatile xdata *)0xfdf7) 
#define CHIPID24 (*(unsigned char volatile xdata *)0xfdf8) 
#define CHIPID25 (*(unsigned char volatile xdata *)0xfdf9) 
#define CHIPID26 (*(unsigned char volatile xdata *)0xfdfa) 
#define CHIPID27 (*(unsigned char volatile xdata *)0xfdfb) 
#define CHIPID28 (*(unsigned char volatile xdata *)0xfdfc) 
#define CHIPID29 (*(unsigned char volatile xdata *)0xfdfd) 
#define CHIPID30 (*(unsigned char volatile xdata *)0xfdfe) 
#define CHIPID31 (*(unsigned char volatile xdata *)0xfdff) 
 
///////////////////////////////////////////////// 
//FC00H-FCFFH 
///////////////////////////////////////////////// 
 
#define MD3 (*(unsigned char volatile xdata *)0xfcf0) 
#define MD2 (*(unsigned char volatile xdata *)0xfcf1) 
#define MD1 (*(unsigned char volatile xdata *)0xfcf2) 
#define MD0 (*(unsigned char volatile xdata *)0xfcf3) 
#define MD5 (*(unsigned char volatile xdata *)0xfcf4) 
#define MD4 (*(unsigned char volatile xdata *)0xfcf5) 
#define ARCON (*(unsigned char volatile xdata *)0xfcf6) 
#define OPCON (*(unsigned char volatile xdata *)0xfcf7) 
 
///////////////////////////////////////////////// 
//FB00H-FBFFH 
///////////////////////////////////////////////// 
 
#define COMEN (*(unsigned char volatile xdata *)0xfb00) 
#define SEGENL (*(unsigned char volatile xdata *)0xfb01) 
#define SEGENH (*(unsigned char volatile xdata *)0xfb02) 
#define LEDCTRL (*(unsigned char volatile xdata *)0xfb03)

===== 印刷页 2036（PDF 页 2073）=====
STC8H系列技术手册  官网: www.STCAI.com   车规 MCU设计公司   【AI自动编程 / 查错 选型 助手】: help.stcaimcu.com   选型: 139 2280 5190 
深圳国芯人工智能有限公司 分销商电话: 0513-89896509 / 55012928 / 55012929 去纯技术交流论坛:www.STCAIMCU.com - 2036 - 
#define LEDCKS (*(unsigned char volatile xdata *)0xfb04) 
#define COM0_DA_L (*(unsigned char volatile xdata *)0xfb10) 
#define COM1_DA_L (*(unsigned char volatile xdata *)0xfb11) 
#define COM2_DA_L (*(unsigned char volatile xdata *)0xfb12) 
#define COM3_DA_L (*(unsigned char volatile xdata *)0xfb13) 
#define COM4_DA_L (*(unsigned char volatile xdata *)0xfb14) 
#define COM5_DA_L (*(unsigned char volatile xdata *)0xfb15) 
#define COM6_DA_L (*(unsigned char volatile xdata *)0xfb16) 
#define COM7_DA_L (*(unsigned char volatile xdata *)0xfb17) 
#define COM0_DA_H (*(unsigned char volatile xdata *)0xfb18) 
#define COM1_DA_H (*(unsigned char volatile xdata *)0xfb19) 
#define COM2_DA_H (*(unsigned char volatile xdata *)0xfb1a) 
#define COM3_DA_H (*(unsigned char volatile xdata *)0xfb1b) 
#define COM4_DA_H (*(unsigned char volatile xdata *)0xfb1c) 
#define COM5_DA_H (*(unsigned char volatile xdata *)0xfb1d) 
#define COM6_DA_H (*(unsigned char volatile xdata *)0xfb1e) 
#define COM7_DA_H (*(unsigned char volatile xdata *)0xfb1f) 
#define COM0_DC_L (*(unsigned char volatile xdata *)0xfb20) 
#define COM1_DC_L (*(unsigned char volatile xdata *)0xfb21) 
#define COM2_DC_L (*(unsigned char volatile xdata *)0xfb22) 
#define COM3_DC_L (*(unsigned char volatile xdata *)0xfb23) 
#define COM4_DC_L (*(unsigned char volatile xdata *)0xfb24) 
#define COM5_DC_L (*(unsigned char volatile xdata *)0xfb25) 
#define COM6_DC_L (*(unsigned char volatile xdata *)0xfb26) 
#define COM7_DC_L (*(unsigned char volatile xdata *)0xfb27) 
#define COM0_DC_H (*(unsigned char volatile xdata *)0xfb28) 
#define COM1_DC_H (*(unsigned char volatile xdata *)0xfb29) 
#define COM2_DC_H (*(unsigned char volatile xdata *)0xfb2a) 
#define COM3_DC_H (*(unsigned char volatile xdata *)0xfb2b) 
#define COM4_DC_H (*(unsigned char volatile xdata *)0xfb2c) 
#define COM5_DC_H (*(unsigned char volatile xdata *)0xfb2d) 
#define COM6_DC_H (*(unsigned char volatile xdata *)0xfb2e) 
#define COM7_DC_H (*(unsigned char volatile xdata *)0xfb2f) 
 
#define TSCHEN1 (*(unsigned char volatile xdata *)0xfb40) 
#define TSCHEN2 (*(unsigned char volatile xdata *)0xfb41) 
#define TSCFG1 (*(unsigned char volatile xdata *)0xfb42) 
#define TSCFG2 (*(unsigned char volatile xdata *)0xfb43) 
#define TSWUTC (*(unsigned char volatile xdata *)0xfb44) 
#define TSCTRL (*(unsigned char volatile xdata *)0xfb45) 
#define TSSTA1 (*(unsigned char volatile xdata *)0xfb46) 
#define TSSTA2 (*(unsigned char volatile xdata *)0xfb47) 
#define TSRT (*(unsigned char volatile xdata *)0xfb48) 
#define TSDAT (*(unsigned int  volatile xdata *)0xfb49)  
#define TSDATH (*(unsigned char volatile xdata *)0xfb49) 
#define TSDATL (*(unsigned char volatile xdata *)0xfb4A)

===== 印刷页 2037（PDF 页 2074）=====
STC8H系列技术手册  官网: www.STCAI.com   车规 MCU设计公司   【AI自动编程 / 查错 选型 助手】: help.stcaimcu.com   选型: 139 2280 5190 
深圳国芯人工智能有限公司 分销商电话: 0513-89896509 / 55012928 / 55012929 去纯技术交流论坛:www.STCAIMCU.com - 2037 - 
#define TSTH00 (*(unsigned int  volatile xdata *)0xfb50)  
#define TSTH00H (*(unsigned char volatile xdata *)0xfb50) 
#define TSTH00L (*(unsigned char volatile xdata *)0xfb51) 
#define TSTH01 (*(unsigned int  volatile xdata *)0xfb52)  
#define TSTH01H (*(unsigned char volatile xdata *)0xfb52) 
#define TSTH01L (*(unsigned char volatile xdata *)0xfb53) 
#define TSTH02 (*(unsigned int  volatile xdata *)0xfb54)  
#define TSTH02H (*(unsigned char volatile xdata *)0xfb54) 
#define TSTH02L (*(unsigned char volatile xdata *)0xfb55) 
#define TSTH03 (*(unsigned int  volatile xdata *)0xfb56)  
#define TSTH03H (*(unsigned char volatile xdata *)0xfb56) 
#define TSTH03L (*(unsigned char volatile xdata *)0xfb57) 
#define TSTH04 (*(unsigned int  volatile xdata *)0xfb58)  
#define TSTH04H (*(unsigned char volatile xdata *)0xfb58) 
#define TSTH04L (*(unsigned char volatile xdata *)0xfb59) 
#define TSTH05 (*(unsigned int  volatile xdata *)0xfb5a)  
#define TSTH05H (*(unsigned char volatile xdata *)0xfb5a) 
#define TSTH05L (*(unsigned char volatile xdata *)0xfb5b) 
#define TSTH06 (*(unsigned int  volatile xdata *)0xfb5c)  
#define TSTH06H (*(unsigned char volatile xdata *)0xfb5c) 
#define TSTH06L (*(unsigned char volatile xdata *)0xfb5d) 
#define TSTH07 (*(unsigned int  volatile xdata *)0xfb5e)  
#define TSTH07H (*(unsigned char volatile xdata *)0xfb5e) 
#define TSTH07L (*(unsigned char volatile xdata *)0xfb5f) 
#define TSTH08 (*(unsigned int  volatile xdata *)0xfb60)  
#define TSTH08H (*(unsigned char volatile xdata *)0xfb60) 
#define TSTH08L (*(unsigned char volatile xdata *)0xfb61) 
#define TSTH09 (*(unsigned int  volatile xdata *)0xfb62)  
#define TSTH09H (*(unsigned char volatile xdata *)0xfb62) 
#define TSTH09L (*(unsigned char volatile xdata *)0xfb63) 
#define TSTH10 (*(unsigned int  volatile xdata *)0xfb64)  
#define TSTH10H (*(unsigned char volatile xdata *)0xfb64) 
#define TSTH10L (*(unsigned char volatile xdata *)0xfb65) 
#define TSTH11 (*(unsigned int  volatile xdata *)0xfb66)  
#define TSTH11H (*(unsigned char volatile xdata *)0xfb66) 
#define TSTH11L (*(unsigned char volatile xdata *)0xfb67) 
#define TSTH12 (*(unsigned int  volatile xdata *)0xfb68)  
#define TSTH12H (*(unsigned char volatile xdata *)0xfb68) 
#define TSTH12L (*(unsigned char volatile xdata *)0xfb69) 
#define TSTH13 (*(unsigned int  volatile xdata *)0xfb6a)  
#define TSTH13H (*(unsigned char volatile xdata *)0xfb6a) 
#define TSTH13L (*(unsigned char volatile xdata *)0xfb6b) 
#define TSTH14 (*(unsigned int  volatile xdata *)0xfb6c)  
#define TSTH14H (*(unsigned char volatile xdata *)0xfb6c) 
#define TSTH14L (*(unsigned char volatile xdata *)0xfb6d) 
#define TSTH15 (*(unsigned int  volatile xdata *)0xfb6e)

===== 印刷页 2038（PDF 页 2075）=====
STC8H系列技术手册  官网: www.STCAI.com   车规 MCU设计公司   【AI自动编程 / 查错 选型 助手】: help.stcaimcu.com   选型: 139 2280 5190 
深圳国芯人工智能有限公司 分销商电话: 0513-89896509 / 55012928 / 55012929 去纯技术交流论坛:www.STCAIMCU.com - 2038 - 
#define TSTH15H (*(unsigned char volatile xdata *)0xfb6e) 
#define TSTH15L (*(unsigned char volatile xdata *)0xfb6f) 
 
#define LCDCFG (*(unsigned char volatile xdata *)0xfb80) 
#define LCDCFG2 (*(unsigned char volatile xdata *)0xfb81) 
#define DBLNTH (*(unsigned char volatile xdata *)0xfb82) 
#define COMLNTHL (*(unsigned char volatile xdata *)0xdb83) 
#define COMLNTHM (*(unsigned char volatile xdata *)0xfb84) 
#define COMLNTHH (*(unsigned char volatile xdata *)0xfb85) 
#define BLINKFRPS (*(unsigned char volatile xdata *)0xfb86) 
#define LCDCR (*(unsigned char volatile xdata *)0xfb87) 
#define COM_ON_A (*(unsigned char volatile xdata *)0xfb88) 
#define COM_ON_B (*(unsigned char volatile xdata *)0xfb89) 
#define SEG_ON_A (*(unsigned char volatile xdata *)0xfb8a) 
#define SEG_ON_B (*(unsigned char volatile xdata *)0xfb8b) 
#define SEG_ON_C (*(unsigned char volatile xdata *)0xfb8c) 
#define SEG_ON_D (*(unsigned char volatile xdata *)0xfb8d) 
#define SEG_ON_E (*(unsigned char volatile xdata *)0xfb8e) 
#define C0SEGV0 (*(unsigned char volatile xdata *)0xfb90) 
#define C0SEGV1 (*(unsigned char volatile xdata *)0xfb91) 
#define C0SEGV2 (*(unsigned char volatile xdata *)0xfb92) 
#define C0SEGV3 (*(unsigned char volatile xdata *)0xfb93) 
#define C0SEGV4 (*(unsigned char volatile xdata *)0xfb94) 
#define C1SEGV0 (*(unsigned char volatile xdata *)0xfb98) 
#define C1SEGV1 (*(unsigned char volatile xdata *)0xfb99) 
#define C1SEGV2 (*(unsigned char volatile xdata *)0xfb9a) 
#define C1SEGV3 (*(unsigned char volatile xdata *)0xfb9b) 
#define C1SEGV4 (*(unsigned char volatile xdata *)0xfb9c) 
#define C2SEGV0 (*(unsigned char volatile xdata *)0xfba0) 
#define C2SEGV1 (*(unsigned char volatile xdata *)0xfba1) 
#define C2SEGV2 (*(unsigned char volatile xdata *)0xfba2) 
#define C2SEGV3 (*(unsigned char volatile xdata *)0xfba3) 
#define C2SEGV4 (*(unsigned char volatile xdata *)0xfba4) 
#define C3SEGV0 (*(unsigned char volatile xdata *)0xfba8) 
#define C3SEGV1 (*(unsigned char volatile xdata *)0xfba9) 
#define C3SEGV2 (*(unsigned char volatile xdata *)0xfbaa) 
#define C3SEGV3 (*(unsigned char volatile xdata *)0xfbab) 
#define C3SEGV4 (*(unsigned char volatile xdata *)0xfbac) 
#define HSPWMA_CFG (*(unsigned char volatile xdata *)0xfbf0) 
#define HSPWMA_ADR (*(unsigned char volatile xdata *)0xfbf1) 
#define HSPWMA_DAT (*(unsigned char volatile xdata *)0xfbf2) 
#define HSPWMB_CFG (*(unsigned char volatile xdata *)0xfbf4) 
#define HSPWMB_ADR (*(unsigned char volatile xdata *)0xfbf5) 
#define HSPWMB_DAT (*(unsigned char volatile xdata *)0xfbf6) 
 
/////////////////////////////////////////////////

===== 印刷页 2039（PDF 页 2076）=====
STC8H系列技术手册  官网: www.STCAI.com   车规 MCU设计公司   【AI自动编程 / 查错 选型 助手】: help.stcaimcu.com   选型: 139 2280 5190 
深圳国芯人工智能有限公司 分销商电话: 0513-89896509 / 55012928 / 55012929 去纯技术交流论坛:www.STCAIMCU.com - 2039 - 
//FA00H-FAFFH 
///////////////////////////////////////////////// 
 
#define DMA_ADC_CFG (*(unsigned char volatile xdata *)0xfa10) 
#define DMA_ADC_CR (*(unsigned char volatile xdata *)0xfa11) 
#define DMA_ADC_STA (*(unsigned char volatile xdata *)0xfa12) 
#define DMA_ADC_RXA (*(unsigned  int volatile xdata *)0xfa17)  
#define DMA_ADC_RXAH (*(unsigned char volatile xdata *)0xfa17) 
#define DMA_ADC_RXAL (*(unsigned char volatile xdata *)0xfa18) 
#define DMA_ADC_CFG2 (*(unsigned char volatile xdata *)0xfa19) 
#define DMA_ADC_CHSW0 (*(unsigned char volatile xdata *)0xfa1a) 
#define DMA_ADC_CHSW1 (*(unsigned char volatile xdata *)0xfa1b) 
 
#define DMA_SPI_CFG (*(unsigned char volatile xdata *)0xfa20) 
#define DMA_SPI_CR (*(unsigned char volatile xdata *)0xfa21) 
#define DMA_SPI_STA (*(unsigned char volatile xdata *)0xfa22) 
#define DMA_SPI_AMT (*(unsigned char volatile xdata *)0xfa23) 
#define DMA_SPI_DONE (*(unsigned char volatile xdata *)0xfa24) 
#define DMA_SPI_TXA (*(unsigned  int volatile xdata *)0xfa25)  
#define DMA_SPI_TXAH (*(unsigned char volatile xdata *)0xfa25) 
#define DMA_SPI_TXAL (*(unsigned char volatile xdata *)0xfa26) 
#define DMA_SPI_RXA (*(unsigned  int volatile xdata *)0xfa27)  
#define DMA_SPI_RXAH (*(unsigned char volatile xdata *)0xfa27) 
#define DMA_SPI_RXAL (*(unsigned char volatile xdata *)0xfa28) 
#define DMA_SPI_CFG2 (*(unsigned char volatile xdata *)0xfa29) 
 
#define DMA_UR1T_CFG (*(unsigned char volatile xdata *)0xfa30) 
#define DMA_UR1T_CR (*(unsigned char volatile xdata *)0xfa31) 
#define DMA_UR1T_STA (*(unsigned char volatile xdata *)0xfa32) 
#define DMA_UR1T_AMT (*(unsigned char volatile xdata *)0xfa33) 
#define DMA_UR1T_DONE (*(unsigned char volatile xdata *)0xfa34) 
#define DMA_UR1T_TXA (*(unsigned  int volatile xdata *)0xfa35)  
#define DMA_UR1T_TXAH (*(unsigned char volatile xdata *)0xfa35) 
#define DMA_UR1T_TXAL (*(unsigned char volatile xdata *)0xfa36) 
#define DMA_UR1R_CFG (*(unsigned char volatile xdata *)0xfa38) 
#define DMA_UR1R_CR (*(unsigned char volatile xdata *)0xfa39) 
#define DMA_UR1R_STA (*(unsigned char volatile xdata *)0xfa3a) 
#define DMA_UR1R_AMT (*(unsigned char volatile xdata *)0xfa3b) 
#define DMA_UR1R_DONE (*(unsigned char volatile xdata *)0xfa3c) 
#define DMA_UR1R_RXA (*(unsigned  int volatile xdata *)0xfa3d)  
#define DMA_UR1R_RXAH (*(unsigned char volatile xdata *)0xfa3d) 
#define DMA_UR1R_RXAL (*(unsigned char volatile xdata *)0xfa3e) 
 
#define DMA_UR2T_CFG (*(unsigned char volatile xdata *)0xfa40) 
#define DMA_UR2T_CR (*(unsigned char volatile xdata *)0xfa41) 
#define DMA_UR2T_STA (*(unsigned char volatile xdata *)0xfa42)
