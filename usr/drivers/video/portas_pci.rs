use alloc::vec::Vec;

// ------------------------- util: portas x86 (PCI) -------------------------
#[inline(always)]
unsafe fn outl(port: u16, val: u32) {
    unsafe { core::arch::asm!("out dx, eax", in("dx") port, in("eax") val, options(nomem, nostack, preserves_flags)); }
}
#[inline(always)]
unsafe fn inl(port: u16) -> u32 {
    let val: u32;
    unsafe { core::arch::asm!("in eax, dx", in("dx") port, out("eax") val, options(nomem, nostack, preserves_flags)); }
    val
}

// 1/2. PCI / identificação GPU
#[derive(Clone, Copy, Debug)]
pub struct DispositivoPci { pub bus: u8, pub device: u8, pub function: u8, pub vendor_id: u16, pub device_id: u16, pub class_code: u8, pub subclass: u8, pub prog_if: u8 }
pub fn pci_ler_config(bus: u8, device: u8, function: u8, offset: u8) -> u32 {
    let addr = (1u32 << 31) | ((bus as u32) << 16) | ((device as u32) << 11) | ((function as u32) << 8) | ((offset as u32) & 0xFC);
    unsafe { outl(0xCF8, addr); inl(0xCFC) }
}
pub fn detectar_gpus_pci() -> Vec<DispositivoPci> {
    let mut gpus = Vec::new();
    for bus in 0u16..64u16 {
        for dev in 0u8..32u8 {
            let vend_dev = pci_ler_config(bus as u8, dev, 0, 0x00);
            let vendor = (vend_dev & 0xFFFF) as u16;
            if vendor == 0xFFFF { continue; }
            let header = ((pci_ler_config(bus as u8, dev, 0, 0x0C) >> 16) & 0xFF) as u8;
            let max_func: u8 = if (header & 0x80) != 0 { 8 } else { 1 };
            for func in 0u8..max_func {
                let vd = pci_ler_config(bus as u8, dev, func, 0x00);
                let vendor_id = (vd & 0xFFFF) as u16;
                if vendor_id == 0xFFFF { continue; }
                let device_id = ((vd >> 16) & 0xFFFF) as u16;
                let class_rev = pci_ler_config(bus as u8, dev, func, 0x08);
                let class_code = ((class_rev >> 24) & 0xFF) as u8;
                let subclass = ((class_rev >> 16) & 0xFF) as u8;
                let prog_if = ((class_rev >> 8) & 0xFF) as u8;
                if class_code == 0x03 { gpus.push(DispositivoPci { bus: bus as u8, device: dev, function: func, vendor_id, device_id, class_code, subclass, prog_if }); }
            }
        }
    }
    gpus
}
pub fn nome_fabricante(vendor_id: u16) -> &'static str { match vendor_id { 0x1234=>"QEMU/Bochs",0x15AD=>"VMware",0x1AF4=>"Red Hat (virtio)",0x8086=>"Intel",0x10DE=>"NVIDIA",0x1002=>"AMD/ATI",0x80EE=>"VirtualBox", _=>"Desconhecido" } }
pub fn nome_modelo(vendor_id: u16, device_id: u16) -> &'static str { match (vendor_id, device_id) { (0x1234,0x1111)=>"QEMU VGA",(0x15AD,0x0405)=>"VMware SVGA II",(0x1AF4,0x1050)=>"Virtio GPU",(0x80EE,0xBEEF)=>"VirtualBox VGA", _=>"GPU genérica" } }
