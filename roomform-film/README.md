# The People vs the Room

A 92-second guided listening film. Danse Macabre plays through the opening, fades into a logarithmic sweep, and returns for a single violin comparison. The walkthrough uses captures from Roomform’s example room. The guided audition and two-style experiment use simulated room responses.

## Screening cues

| Time | Picture and sound |
| --- | --- |
| 0:12 | The orchestra begins a 2.84-second fade, and the sofa introduces the rising test tone. |
| 0:15 | The measurement sweep rises from 30 Hz to 12 kHz. |
| 0:29 | A four-second funk excerpt introduces a nasal resonance around 900 Hz. |
| 0:37 | Listen for that ring in the violins. The same six-second phrase returns with correction at 0:43. |
| 0:49 | Light touch and Auto match address the same two peaks on a continuous musical passage. Both use the Even balance target and a 1 kHz correction ceiling. |
| 1:05 | A filter slip and illustrative phone player show how to open parametric EQ, add two bell filters and enable them. The entered gain changes the depth of the curve and the Q changes its width. |
| 1:22.45 | The phone switch applies the two fitted filters to the recording in progress. |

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
cargo run --release -- preview 65s
cargo run --release -- render -o Roomform-hackathon.mp4
```
