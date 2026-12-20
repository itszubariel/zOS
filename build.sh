#!/bin/bash
set -e
cd "$(dirname "$0")"

TARGET=x86_64-unknown-none
IMG=zos.img

build_user() {
    mkdir -p user/bin
    RUSTFLAGS="-C link-arg=-T$PWD/user/user.ld -C relocation-model=static -C link-arg=-z -C link-arg=max-page-size=4096" \
        cargo build --release --target $TARGET --manifest-path user/Cargo.toml --target-dir user/target
    for f in user/src/bin/*.rs; do
        n=$(basename "$f" .rs)
        cp user/target/$TARGET/release/$n user/bin/$n
    done
}

build_all() {
    build_user
    mkdir -p isodir/boot/grub
    nasm -f elf64 boot/boot.s -o boot/boot.o
    cargo build --release --target $TARGET
    ld -n -z max-page-size=4096 --no-warn-rwx-segments -o isodir/boot/zos.bin -T linker.ld \
        boot/boot.o target/$TARGET/release/libzos.a
    grub-mkrescue -o zos.iso isodir 2>/dev/null
    [ -f $IMG ] || dd if=/dev/zero of=$IMG bs=1M count=16 status=none
}

QEMU_ARGS=(
    -cdrom zos.iso
    -drive file=$IMG,format=raw,if=ide,index=0
    -m 256 -rtc base=localtime
)

run_qemu() {
    local disp=(-display gtk,grab-on-hover=on,zoom-to-fit=off)
    qemu-system-x86_64 -display help 2>/dev/null | grep -q gtk || disp=()
    local accel=()
    [ -w /dev/kvm ] && accel=(-enable-kvm -cpu host)
    qemu-system-x86_64 "${QEMU_ARGS[@]}" "${disp[@]}" "${accel[@]}" "$@"
}

case "$1" in
    all)   build_all; run_qemu ;;
    build) build_all ;;
    run)   run_qemu ;;
    clean) cargo clean; rm -rf user/target user/bin; rm -f boot/boot.o zos.iso isodir/boot/zos.bin ;;
    *)     echo "Usage: $0 [all|build|run|clean]" ;;
esac
