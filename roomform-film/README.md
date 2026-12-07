# The People vs the Room

A 2-minute 35-second hackathon film about measuring a listening seat, trying corrections and entering the chosen settings in a player. Roomform’s measurement controls and calibration dialog appear in close-up. The room and phone are illustrations. The fitting example uses Roomform’s optimizer on a simulated room.

## Screening cues

| Time | Picture and sound |
| --- | --- |
| 0:00–0:13 | A plucked tune changes color in the illustrated room. Follow its direct and reflected paths to the sofa. |
| 0:13–0:33 | Place a phone or laptop’s built-in mic at ear height, measure with a rising tone and see how Auto calibrate compares candidates. |
| 0:33–0:50 | Hear three simulated sweeps. The gray outlines preview the level of each tone. Color follows the audio. |
| 0:50–1:23 | A gray dot previews a selected piano note. The same bass and melody keys light in both 14-second takes. The trace below measures energy near 480 Hz as a share of the sound at the seat. The boxy take deliberately exaggerates that ring. |
| 1:23–1:41 | Compare Light touch (3) and Auto match (1) on the same nine-second phrase and modeled room. |
| 1:41–1:59 | Hear a personal bass lift on top of correction, then see how one player EQ can apply Roomform's filters. |
| 1:59–2:35 | Enter frequency, gain and Q on a phone, turn EQ on and return to the music. |

## Filter bench

The algorithm demonstration models two +9 dB peaks, at 480 Hz (Q 1.6) and 900 Hz (Q 3). Sample this response with bandResponse at fineFs in src/profile.ts. Call optimize with the display and detail curves, the flat target and default settings except for algorithm and maxHz (1 kHz). Light touch returned two narrow, shallow cuts, 486 Hz at −1 dB (Q 3.84) and 892 Hz at −1.5 dB (Q 5.76). Auto match returned 461 Hz at −7.4 dB (Q 1.99) and 981 Hz at −9.4 dB (Q 1.13). Identical parameters drive the sound, curve and phone walkthrough. The meter shows the deepest cut and the dial shows the higher filter’s Q. The graph shows the modeled room response, before playback loudness adjustments.

## Soundtrack

[Sneaky Snitch by Kevin MacLeod](https://incompetech.com/music/royalty-free/index.html?isrc=USUAN1100772) and [Gymnopédie No. 1 performed by Kevin MacLeod](https://incompetech.com/music/royalty-free/index.html?isrc=USUAN1100787) are used under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). The film excerpts, repeats, filters and levels the recording. The four-second measurement sweep is separate.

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
