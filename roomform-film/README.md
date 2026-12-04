# The People vs the Room

A 95-second music-led courtroom film about Roomform. A flying record becomes a loudspeaker, the listening seat testifies, and the audience gets a blind vote. The walkthrough uses captures from Roomform’s example room. The listening comparison and the fitting demonstration use a simulated room.

## Screening cues

| Time | Picture and sound |
| --- | --- |
| 0:15 | Roomform’s four-second logarithmic sweep. |
| 0:29 | The same recorded riff twice. First a 480 Hz coloration, then a 900 Hz coloration. |
| 0:41 | Two blind takes. The second removes both simulated peaks. |
| 0:53 | Audience ballot, followed by a two-second alternating replay. |
| 1:05 | A rotary range selector, moving-coil meter and response scope show four settings on the same four-second passage. |
| 1:21 | An EQ slip prints the final Auto match filters. |
| 1:28 | The band plays out. |

## Filter bench

The room model cascades +9 dB peaking filters at 480 Hz (Q 1.6) and 900 Hz (Q 3). The blind comparison contrasts that model with the dry recording, with a playback trim for comparable loudness.

The four-way experiment runs the same modeled response through the app’s fitting logic. Sample the model with bandResponse at fineFs in src/profile.ts. Call optimize with the display and detail curves, the flat target and default settings except for algorithm and maxHz. Light touch at 500 Hz returns a 1 dB cut at 486 Hz. Auto match at 500 Hz returns a 9.5 dB cut at 480 Hz. At 1 kHz, Auto match returns two cuts, at 461 Hz and 981 Hz. The film uses the resulting frequency, gain and Q values for both audio and animation. The meter shows the deepest individual cut. The scope shows the combined room and correction response before playback loudness matching.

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
