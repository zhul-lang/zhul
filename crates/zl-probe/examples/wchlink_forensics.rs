//! WCH-Link 取证工具：只读描述符 + 发最少的探测帧，把**原始字节**打出来。
//!
//! 用法：`cargo run -p zl-probe --example wchlink_forensics`
//!
//! 这是一个**诊断工具**，不属于 `zl` 命令面；它不写芯片，只做：
//! ①打印设备/配置/字符串描述符原文；②按接口逐个 claim 并试 `0x81` 帧头的
//! GetProbeInfo（`0x0d/0x01`）与 AttachChip（`0x0d/0x02`）；③把每次收发的
//! 十六进制原样贴出。任何失败都打印而不中断（取证要看到全部尝试）。

#![allow(missing_docs)]

use std::time::Duration;

use nusb::MaybeFuture;
use nusb::descriptors::TransferType;
use nusb::transfer::{Buffer, Bulk, In, Out};

const VID: u16 = 0x1a86;
const PID: u16 = 0x8010;

fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<Vec<_>>()
        .join(" ")
}

fn main() {
    if let Err(e) = run() {
        eprintln!("forensics failed: {e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let devices: Vec<_> = nusb::list_devices().wait()?.collect();
    println!("== nusb devices: {} ==", devices.len());
    for d in &devices {
        println!(
            "  {:04x}:{:04x} product={:?} serial={:?} class={:02x}/{:02x}/{:02x}",
            d.vendor_id(),
            d.product_id(),
            d.product_string(),
            d.serial_number(),
            d.class(),
            d.subclass(),
            d.protocol()
        );
    }
    let Some(info) = devices
        .iter()
        .find(|d| d.vendor_id() == VID && d.product_id() == PID)
    else {
        println!("WCH-Link {VID:04x}:{PID:04x} NOT FOUND");
        return Ok(());
    };

    println!("== DeviceInfo ==");
    println!("{info:#?}");
    println!(
        "device_version=0x{:04x} usb_version=0x{:04x} class=0x{:02x}/0x{:02x}/0x{:02x}",
        info.device_version(),
        info.usb_version(),
        info.class(),
        info.subclass(),
        info.protocol()
    );
    for i in info.interfaces() {
        println!(
            "iface {} class=0x{:02x}/0x{:02x}/0x{:02x} string={:?}",
            i.interface_number(),
            i.class(),
            i.subclass(),
            i.protocol(),
            i.interface_string()
        );
    }

    let device = info.open().wait()?;

    let dd = device.device_descriptor();
    let dd_bytes = dd.as_bytes();
    println!(
        "\n== raw DEVICE descriptor ({} B) ==\n{}",
        dd_bytes.len(),
        hex(dd_bytes)
    );
    println!(
        "bLength={} bDescriptorType=0x{:02x} bcdUSB=0x{:04x} class=0x{:02x}/0x{:02x}/0x{:02x} bcdDevice=0x{:04x} iMfr={} iProd={} iSerial={} bNumConfigurations={}",
        dd_bytes[0],
        dd_bytes[1],
        dd.usb_version(),
        dd.class(),
        dd.subclass(),
        dd.protocol(),
        dd.device_version(),
        dd.manufacturer_string_index().map(|v| v.get()).unwrap_or(0),
        dd.product_string_index().map(|v| v.get()).unwrap_or(0),
        dd.serial_number_string_index()
            .map(|v| v.get())
            .unwrap_or(0),
        dd.num_configurations()
    );
    let i_mfr = dd.manufacturer_string_index().map(|v| v.get()).unwrap_or(0);
    let i_prod = dd.product_string_index().map(|v| v.get()).unwrap_or(0);
    let i_serial = dd
        .serial_number_string_index()
        .map(|v| v.get())
        .unwrap_or(0);

    let cfg_raw = device
        .get_descriptor(0x02, 0, 0, Duration::from_secs(1))
        .wait()?;
    println!(
        "\n== raw CONFIG descriptor ({} B) ==\n{}",
        cfg_raw.len(),
        hex(&cfg_raw)
    );

    for (idx, name) in [
        (i_mfr, "iManufacturer"),
        (i_prod, "iProduct"),
        (i_serial, "iSerialNumber"),
    ] {
        if idx == 0 {
            continue;
        }
        match device
            .get_string_descriptor(
                std::num::NonZeroU8::new(idx).unwrap(),
                0x0409,
                Duration::from_secs(1),
            )
            .wait()
        {
            Ok(s) => println!("{name}[{idx}] = {s:?}"),
            Err(e) => println!("{name}[{idx}] = <error {e}>"),
        }
    }
    for idx in 1u8..=5 {
        if let Ok(raw) = device
            .get_descriptor(0x03, idx, 0x0409, Duration::from_secs(1))
            .wait()
        {
            println!("string[{idx}] raw = {}", hex(&raw));
        }
    }

    println!("\n== parsed configuration ==");
    let cfg = device.active_configuration()?;
    println!(
        "configuration_value={} bmAttributes=0x{:02x} max_power={}mA",
        cfg.configuration_value(),
        cfg.descriptors().as_bytes()[7],
        cfg.max_power()
    );
    let mut ifaces = Vec::new();
    for interface in cfg.interfaces() {
        for alt in interface.alt_settings() {
            println!(
                "iface {} alt {} class=0x{:02x}/0x{:02x}/0x{:02x} num_endpoints={}",
                alt.interface_number(),
                alt.alternate_setting(),
                alt.class(),
                alt.subclass(),
                alt.protocol(),
                alt.num_endpoints()
            );
            let mut eps = Vec::new();
            for ep in alt.endpoints() {
                println!(
                    "  ep 0x{:02x} transfer={:?} max_packet={} interval={}",
                    ep.address(),
                    ep.transfer_type(),
                    ep.max_packet_size(),
                    ep.interval()
                );
                if ep.transfer_type() == TransferType::Bulk {
                    eps.push(ep.address());
                }
            }
            ifaces.push((alt.interface_number(), alt.alternate_setting(), eps));
        }
    }

    // 只读描述符完成后，逐个接口试协议帧。每次重新打开设备，避免上一个 claim 影响。
    println!("\n== protocol probes ==");
    for (iface, alt, eps) in ifaces {
        if alt != 0 {
            continue;
        }
        for &ep_out in eps.iter().filter(|&&a| a & 0x80 == 0) {
            let ep_in = ep_out | 0x80;
            if !eps.contains(&ep_in) {
                continue;
            }
            println!("\n-- iface {iface} ep_out=0x{ep_out:02x} ep_in=0x{ep_in:02x} --");
            if let Err(e) = probe_pair(iface, ep_out, ep_in) {
                println!("   pair failed: {e}");
            }
        }
    }

    Ok(())
}

fn probe_pair(iface: u8, ep_out: u8, ep_in: u8) -> Result<(), Box<dyn std::error::Error>> {
    let info = nusb::list_devices()
        .wait()?
        .find(|d| d.vendor_id() == VID && d.product_id() == PID)
        .ok_or("device disappeared")?;
    let device = info.open().wait()?;
    let interface = device.claim_interface(iface).wait()?;
    let mut out = interface.endpoint::<Bulk, Out>(ep_out)?;
    let mut inp = interface.endpoint::<Bulk, In>(ep_in)?;
    println!(
        "   claimed; out.max_packet={} in.max_packet={}",
        out.max_packet_size(),
        inp.max_packet_size()
    );

    for (name, frame) in [
        ("GetProbeInfo  0d/01", [0x81u8, 0x0d, 0x01, 0x01].as_slice()),
        ("GetProbeInfo2 0d/00", [0x81u8, 0x0d, 0x01, 0x00].as_slice()),
        ("AttachChip    0d/02", [0x81u8, 0x0d, 0x01, 0x02].as_slice()),
        (
            "SetSpeed hi   0c",
            [0x81u8, 0x0c, 0x02, 0x09, 0x01].as_slice(),
        ),
    ] {
        println!("   TX {name}: {}", hex(frame));
        match out
            .transfer_blocking(frame.to_vec().into(), Duration::from_millis(500))
            .into_result()
        {
            Ok(buf) => println!("     bulk-out ok ({} B)", buf.len()),
            Err(e) => {
                println!("     bulk-out ERR {e}");
                continue;
            }
        }
        let done = inp.transfer_blocking(Buffer::new(64), Duration::from_millis(700));
        match done.into_result() {
            Ok(buf) => {
                println!("     RX {} B: {}", buf.len(), hex(&buf));
                if buf.len() >= 3 {
                    println!(
                        "     header: 0x{:02x} 0x{:02x} len={} (actual payload {})",
                        buf[0],
                        buf[1],
                        buf[2],
                        buf.len().saturating_sub(3)
                    );
                }
            }
            Err(e) => println!("     RX ERR {e}"),
        }
    }
    drop(inp);
    drop(out);
    interface.release().wait()?;
    Ok(())
}
