#!/bin/bash
set -e
cd "$(dirname "$0")/.."

OUT=${1:-smoke}
WAIT=${SMOKE_WAIT:-45}
mkdir -p "$OUT"
rm -f "$OUT/screen.ppm" "$OUT/serial.log" "$OUT/monitor.sock"

[ -f zos.img ] || dd if=/dev/zero of=zos.img bs=1M count=16 status=none
cp zos.img "$OUT/disk.img"

qemu-system-x86_64 \
    -cdrom zos.iso \
    -drive file="$OUT/disk.img",format=raw,if=ide,index=0 \
    -m 256 -display none -no-reboot \
    -serial file:"$OUT/serial.log" \
    -monitor unix:"$OUT/monitor.sock",server,nowait &
QEMU=$!
trap 'kill $QEMU 2>/dev/null || true' EXIT

sleep "$WAIT"
kill -0 $QEMU 2>/dev/null || { echo "smoke: qemu exited early"; exit 1; }

echo "screendump $OUT/screen.ppm" | python3 -c '
import socket, sys, time
s = socket.socket(socket.AF_UNIX)
s.connect(sys.argv[1])
time.sleep(0.5)
s.sendall(sys.stdin.read().encode() + b"\n")
time.sleep(2)
' "$OUT/monitor.sock"

python3 - "$OUT/screen.ppm" <<'PY'
import sys
data = open(sys.argv[1], "rb").read()
parts = data.split(b"\n", 3)
if parts[0] != b"P6":
    sys.exit("smoke: not a P6 image")
w, h = map(int, parts[1].split())
pix = parts[3]
if len(pix) < w * h * 3:
    sys.exit("smoke: truncated screenshot")
colours = set()
lit = 0
for i in range(0, w * h * 3, 3 * 97):
    p = pix[i:i + 3]
    colours.add(p)
    if p != b"\x00\x00\x00":
        lit += 1
print(f"smoke: {w}x{h}, {len(colours)} distinct colours, {lit} lit samples")
if len(colours) < 4 or lit < 50:
    sys.exit("smoke: screen looks blank")
print("smoke: ok")
PY
