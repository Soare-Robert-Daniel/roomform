# The People vs the Room

A 2-minute 24-second listening film. Animated instruments share the frame with close-ups captured from Roomform’s measurement controls and calibration dialog. The rooms, response curves and phone player illustrate the workflow. The algorithms and printed filter values use Roomform’s actual fitting code on a simulated room.

## Screening cues

| Time | Picture and sound |
| --- | --- |
| 0:00–0:23 | A plucked synth hook takes on the exaggerated color of the illustrated room. At 0:13 the color drops away while the music continues. |
| 0:23–0:38 | Place the microphone, select Rising tone in the app, and start the four-second sweep at 0:29. |
| 0:38–0:50 | Follow the pointer to Auto calibrate, see the actual confirmation, then watch the recorder check the result. |
| 0:50–1:28 | Count three plucked notes. The original starts at 0:56 and the corrected replay at 1:12. The first three notes fall at 0.25, 1.00 and 2.00 seconds into each take. |
| 1:28–1:48 | The beat carries through to the fitting bench. Light touch plays for ten seconds, then Auto match takes over. |
| 1:48–2:16 | Enter both bell filters on a phone. Turning EQ on at 2:12 applies the settings to the music. |
| 2:16–2:24 | The drum machine and synth take the music out. |

## Filter bench

The listening example exaggerates the midrange with a +4.5 dB bell at 450 Hz (Q 0.8) and attenuates the treble with a −12 dB high shelf at 1.55 kHz. The corrected take restores the source recording. This ear-training example is separate from the actual optimizer demonstration below. Playback trims match the loudness of the repeated recording.

The algorithm demonstration models two +9 dB peaks, at 480 Hz (Q 1.6) and 900 Hz (Q 3). Sample this response with bandResponse at fineFs in src/profile.ts. Call optimize with the display and detail curves, the flat target and default settings except for algorithm and maxHz (1 kHz). Light touch returned two narrow, shallow cuts, 486 Hz at −1 dB (Q 3.84) and 892 Hz at −1.5 dB (Q 5.76). Auto match returned 461 Hz at −7.4 dB (Q 1.99) and 981 Hz at −9.4 dB (Q 1.13). Identical parameters drive the sound, curve and phone walkthrough. The meter shows the deepest cut and the dial shows the higher filter’s Q. The graph shows the modeled room response, before playback loudness adjustments.

## Soundtrack

*Three Lights* is an original 120 BPM French-house score composed for Roomform. Its A–C–E hook sits over four-on-the-floor drums, syncopated chord chops and a moving bassline. The same phrase runs through both listening examples. The music is centered in mono so the comparison also works through a single speaker.

For a quick sound check, play `Three-Lights-call-test.ogg`. It contains the two 16-second listening takes encoded as 16 kb/s mono Opus. The correction starts at 0:16. This is a local compression test; Zoom’s processing and each attendee’s connection can vary.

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
