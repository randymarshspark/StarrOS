use std::process::Command;

fn main() {
    let uefi_path = env!("UEFI_PATH");

    let mut cmd = Command::new("qemu-system-x86_64");
    cmd.arg("-audiodev")
        .arg("pa,id=snd0")
        .arg("-machine")
        .arg("pcspk-audiodev=snd0");
    cmd.arg("-drive")
        .arg("if=pflash,format=raw,readonly=on,file=/usr/share/edk2/x64/OVMF_CODE.4m.fd");
    cmd.arg("-drive")
        .arg(format!("format=raw,file={}", uefi_path));

    cmd.arg("-device").arg("isa-debug-exit,iobase=0xf4,iosize=0x04");
    cmd.arg("-drive").arg("file=disk.img,format=raw,index=1,media=disk");
    cmd.arg("-netdev").arg("user,id=net0").arg("-device").arg("rtl8139,netdev=net0");
    let mut child = cmd.spawn().unwrap();
    child.wait().unwrap();
}
