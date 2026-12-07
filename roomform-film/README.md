# The People vs the Room

A 1-minute 55-second hackathon film about measuring a listening seat, trying corrections and entering the chosen settings in a player. Roomform’s measurement controls and calibration dialog appear in close-up. The room and phone are illustrations. The fitting example uses Roomform’s optimizer on a simulated room.

## Screening cues

| Time | Picture and sound |
| --- | --- |
| 0:00–0:09 | A plucked tune changes color in the illustrated room. Follow its direct and reflected paths to the sofa. |
| 0:09–0:25 | Place the microphone, measure with a rising tone and see how Auto calibrate compares candidates. |
| 0:25–0:45 | Follow the footsteps. The same phrase plays with a simulated 430 Hz room resonance and with it removed. |
| 0:45–1:07 | Try Light touch (3), then Auto match (1). Both styles use the same four bars, listening target and simulated room. Two record sleeves identify the listening passes. |
| 1:07–1:19 | Room correction aims for a measured target. Hear an optional personal bass lift over the correction. |
| 1:19–1:55 | Enter the filters on a phone, turn EQ on and return to the music. |

## Filter bench

The algorithm demonstration models two +9 dB peaks, at 480 Hz (Q 1.6) and 900 Hz (Q 3). Sample this response with bandResponse at fineFs in src/profile.ts. Call optimize with the display and detail curves, the flat target and default settings except for algorithm and maxHz (1 kHz). Light touch returned two narrow, shallow cuts, 486 Hz at −1 dB (Q 3.84) and 892 Hz at −1.5 dB (Q 5.76). Auto match returned 461 Hz at −7.4 dB (Q 1.99) and 981 Hz at −9.4 dB (Q 1.13). Identical parameters drive the sound, curve and phone walkthrough. The meter shows the deepest cut and the dial shows the higher filter’s Q. The graph shows the modeled room response, before playback loudness adjustments.

## Soundtrack

[Sneaky Snitch by Kevin MacLeod](https://incompetech.com/music/royalty-free/index.html?isrc=USUAN1100772) is used under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). The film excerpts, repeats, filters and levels the recording. The four-second measurement sweep is separate.

## Rebuild

From this directory on macOS with Metal:

```sh
cargo run --release -- preview 58s
cargo run --release -- render -o Roomform-hackathon.mp4
```

## Beginner listening study

Play `Roomform-listening-study.mp4` for the separate 19.2-second audition. Two equal-length takes repeat the same drum passage at matched loudness. A uses illustrative room EQ and B uses the source recording.

Music: [Funk Trunk by Ketsa](https://freemusicarchive.org/music/Ketsa/cc-by-free-to-use-for-anything/funk-trunk/), used under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). The preview excerpts, repeats, filters and levels the recording. The illustration is original.

To rebuild, run `cargo run --release --example listening -- render -o Roomform-listening-study.mp4` from this directory.
