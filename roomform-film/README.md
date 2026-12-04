# The People vs the Room

A 79-second music-led courtroom film about Roomform. The listening seat testifies, a box-headed keyboard and a horn introduce two troublesome frequencies, and the audience gets a blind vote. The walkthrough uses captures from Roomform’s example room. The listening test uses a separate, deliberately exaggerated simulation.

## Listening cues

- 0:15–0:19 — Roomform’s logarithmic measurement sweep.
- 0:29–0:37 — Solo instrument clues for the boxy 480 Hz sound and nasal 900 Hz ring.
- 0:41–0:53 — Two six-second takes of the same performance with visually identical playback cues. Choose one before the reveal.
- 0:57–1:05 — Four two-second excerpts alternate between original and corrected. The animated response shows the EQ response before playback loudness matching.
- 1:05 — The printed example shows the two filters to enter in a parametric EQ.

Two cascaded peaking filters simulate room coloration at 480 Hz (+9 dB, Q 1.6) and 900 Hz (+9 dB, Q 3). The corrected version removes both. A constant audition trim on the original brings playback loudness close to the corrected take. The soundtrack includes original garage funk, plucked strings, solo keys and horn, synth and brass.

## Rebuild

From this directory on macOS with Metal:

```sh
cargo run --release -- preview 29s
cargo run --release -- render -o Roomform-hackathon.mp4
```

The reproducible stereo score and its instruments are in tools/trial-score.rs.
