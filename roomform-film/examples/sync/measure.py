"""Measure the rendered mono mix on the same 30 fps clock as the picture."""
import array
import math
import pathlib
import subprocess
import sys

def frames(filter_chain):
    command = ["ffmpeg", "-v", "error", "-i", sys.argv[1], "-vn", "-af",
               filter_chain, "-ar", "24000", "-ac", "1", "-f", "f32le", "-"]
    samples = array.array("f", subprocess.check_output(command))
    return [math.sqrt(sum(x*x for x in samples[i:i+800])/800)
            for i in range(0, len(samples)-799, 800)]

mix = frames("anull")
band = frames("bandpass=f=480:t=q:w=3")
# One scale for all three sweeps. For piano, display the share of the
# signal energy in the selected band; overall playback gain cancels.
reference = max(mix[:17*30])
levels = [r/reference if i < 17*30 else (band[i]/max(r,0.001))**2
          for i,r in enumerate(mix)]
out = pathlib.Path(__file__).with_name("levels.csv")
out.write_text("".join(f"{min(1,x):.5f}\n" for x in levels[:1500]))
for start,secs in [(2,4),(7,4),(12,4),(21,14),(35,14)]:
    excerpt = levels[start*30:(start+secs)*30]
    print(start, round(max(excerpt),3), round(sum(excerpt)/len(excerpt),3))
