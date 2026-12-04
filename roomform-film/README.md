# The People vs the Room

A 2-minute 52-second illustrated listening film. Every scene is drawn and animated in fframes. The rooms, response curves and phone player illustrate the workflow. The algorithms and printed filter values use Roomform’s actual fitting code on a simulated room.

## Screening cues

| Time | Picture and sound |
| --- | --- |
| 0:00–0:23 | The orchestra opens the film. The listening seat receives the direct sound and its reflection. |
| 0:23–0:41 | Place a microphone at the seat. A four-second sweep begins at 0:29, and the recorder holds its trace for inspection. |
| 0:41–0:58 | An animated recorder follows the target, trial and recheck. |
| 0:58–1:36 | The listening desk holds its position. A six-second pickup leads to 16 seconds of original violin at 1:04. The corrected performance starts at 1:20. |
| 1:36–2:04 | One groove continues for 28 seconds. Light touch plays for 14 seconds, then Auto match takes over with the same target and range. |
| 2:04–2:42 | Enter both bell filters on a phone. Gain controls the depth of the cut. Q controls its width. The correction becomes audible when EQ switches on at 2:37. |
| 2:42–2:52 | The band plays out. |

## Filter bench

The violin comparison isolates one +9 dB peaking filter at 900 Hz (Q 3). The corrected version removes it. Playback trims match the loudness of the repeated recording.

The algorithm demonstration models two +9 dB peaks, at 480 Hz (Q 1.6) and 900 Hz (Q 3). Sample this response with bandResponse at fineFs in src/profile.ts. Call optimize with the display and detail curves, the flat target and default settings except for algorithm and maxHz (1 kHz). Light touch returned two narrow, shallow cuts, 486 Hz at −1 dB (Q 3.84) and 892 Hz at −1.5 dB (Q 5.76). Auto match returned 461 Hz at −7.4 dB (Q 1.99) and 981 Hz at −9.4 dB (Q 1.13). Identical parameters drive the sound, curve and phone walkthrough. The meter shows the deepest cut and the dial shows the higher filter’s Q. The graph shows the modeled room response, before playback loudness adjustments.

## Music credits

Kevin MacLeod recordings from the Roomform playlist, used under [Creative Commons Attribution 4.0](https://creativecommons.org/licenses/by/4.0/). The film excerpts, edits, fades, adjusts levels and filters these recordings.

- [Funkorama](https://incompetech.com/music/royalty-free/index.html?isrc=USUAN1100474)
- [Danse Macabre](https://incompetech.com/music/royalty-free/index.html?isrc=USUAN1100546)
- [Cipher](https://incompetech.com/music/royalty-free/index.html?isrc=USUAN1100844)

## Rebuild

From this directory on macOS with Metal:

```sh
cargo run --release -- preview 58s
cargo run --release -- render -o Roomform-hackathon.mp4
```
