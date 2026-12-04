# Roomform hackathon film

A 72-second music-led film. A rattling picture frame introduces the problem. A furnished, slow-motion room cutaway shows direct sound and one wall reflection reaching the listener by different paths. Roomform’s example interface takes the viewer from microphone placement and measurement to target selection, automatic verification and EQ export.

## Listening comparison

At 0:45 and 0:52, the same stereo passage plays from the same source position and at the same track gain. A bell filter models an 8 dB peak at 130 Hz in the first pass and a 2 dB residual peak after a 6 dB cut in the second. The comparison graphic depicts this simulated response. The earlier product capture uses Roomform’s built-in example room.

## Sound

“Bossa Antigua” by Kevin MacLeod, excerpted from Roomform’s playlist with edits, gain changes and EQ. [Original recording](https://incompetech.com/music/royalty-free/index.html?isrc=USUAN1700069) · [Creative Commons Attribution 4.0](https://creativecommons.org/licenses/by/4.0/). The frame rattle, switch click and two-note confirmation were synthesized for this film. The four-second sweep comes from Roomform’s probe.

## Preview and export

On macOS with Metal, from this directory:

```sh
cargo run --release -- preview 0s
cargo run --release -- render -o Roomform-hackathon.mp4
```

The timing and mix are in `src/lib.rs`, the interiors in `src/room.rs`, the reflection diagram in `src/paths.rs` and the A/B graph in `src/result.rs`.
