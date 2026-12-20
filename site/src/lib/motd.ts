const lines = [
  "Tip: Alt+Tab switches windows, Ctrl+Alt+T opens a terminal.",
  "Tip: type smptest in the terminal to use every CPU core.",
  "Tip: zfetch shows the system at a glance.",
  "Tip: drag a window by its title bar, resize it from the corner.",
  "Tip: play /home/guest/Music/chime.wav plays a sound.",
  "Tip: run hello. It is a real program running in ring 3.",
  "Tip: curl -k skips the certificate check on purpose. Use it rarely.",
  "Tip: sync writes the filesystem to the disk image.",
  "Tip: pkg list shows what you can install from zosrs.com.",
  "Tip: the Player app plays the WAV files in /home/guest/Music.",
  "Tip: ifconfig shows your IPv4 and IPv6 addresses.",
  "Tip: open Snake from the launcher for a break.",
];

export function motdFor(date: Date) {
  const day = Math.floor(date.getTime() / 86400000);
  return lines[day % lines.length];
}
