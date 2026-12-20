let ctx: AudioContext | null = null;

function audio() {
  if (!ctx) {
    const AC = window.AudioContext || (window as unknown as { webkitAudioContext: typeof AudioContext }).webkitAudioContext;
    ctx = new AC();
  }
  if (ctx.state === "suspended") void ctx.resume();
  return ctx;
}

export function playNotes(notes: [number, number][]) {
  const a = audio();
  let t = a.currentTime + 0.02;
  for (const [freq, ms] of notes) {
    if (freq > 0) {
      const osc = a.createOscillator();
      const gain = a.createGain();
      osc.type = "sine";
      osc.frequency.value = freq;
      gain.gain.setValueAtTime(0.0001, t);
      gain.gain.exponentialRampToValueAtTime(0.09, t + 0.015);
      gain.gain.exponentialRampToValueAtTime(0.0001, t + ms / 1000);
      osc.connect(gain).connect(a.destination);
      osc.start(t);
      osc.stop(t + ms / 1000 + 0.02);
    }
    t += ms / 1000;
  }
}

export const tunes: Record<string, [number, number][]> = {
  "chime.wav": [[659, 160], [784, 160], [1047, 320]],
  "scale.wav": [[262, 200], [294, 200], [330, 200], [349, 200], [392, 200], [440, 200], [494, 200], [523, 400]],
  "alert.wav": [[880, 140], [660, 140], [880, 140], [660, 140], [880, 140], [660, 280]],
  "arpeggio.wav": [[262, 180], [330, 180], [392, 180], [523, 180], [392, 180], [330, 180], [262, 360]],
  "lullaby.wav": [[330, 300], [330, 300], [392, 600], [330, 300], [330, 300], [392, 600], [330, 300], [392, 300], [523, 450], [494, 150], [440, 300], [440, 300], [392, 600]],
  "fanfare.wav": [[262, 150], [0, 40], [262, 150], [0, 40], [262, 150], [0, 40], [349, 500], [440, 250], [523, 700]],
};
