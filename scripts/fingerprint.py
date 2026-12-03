"""Rebuild track spectra with uv run --with numpy --with imageio-ffmpeg scripts/fingerprint.py."""
import json
import subprocess
from pathlib import Path

import imageio_ffmpeg
import numpy as np

root = Path(__file__).resolve().parents[1]
rate, size = 24000, 8192
hz = np.fft.rfftfreq(size, 1 / rate)
edges = 40 * 2 ** ((np.arange(82) - 0.5) / 10)
window = np.hanning(size)
profiles = {}
for path in sorted((root / "public/music").glob("*")):
    if path.suffix not in {".mp3", ".m4a"}:
        continue
    pcm = subprocess.check_output([imageio_ffmpeg.get_ffmpeg_exe(), "-v", "error",
        "-i", str(path), "-ac", "2", "-ar", str(rate), "-f", "f32le", "-"])
    frames = np.frombuffer(pcm, dtype="<f4").reshape(-1, 2)
    power = np.zeros(len(hz))
    for start in range(0, len(frames) - size + 1, size // 2):
        spectrum = np.fft.rfft(frames[start:start + size] * window[:, None], axis=0)
        power += (abs(spectrum) ** 2).sum(axis=1)
    energy = np.histogram(hz, edges, weights=power)[0] / power.sum()
    profiles[path.name] = energy.round(6).tolist()
(root / "src/track-energy.json").write_text(json.dumps(profiles, separators=(",", ":")) + "\n")
