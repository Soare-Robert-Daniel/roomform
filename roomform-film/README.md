# The People vs the Room

A 2-minute 47-second hackathon film about measuring a listening seat, trying corrections and entering the chosen settings in a player. Roomform’s measurement controls and calibration dialog appear in close-up. The room and phone are illustrations. The fitting example uses Roomform’s optimizer on a simulated room.

## Screening cues

| Time | Picture and sound |
| --- | --- |
| 0:00–0:13 | A plucked tune changes color in the illustrated room. Follow its direct and reflected paths to the sofa. |
| 0:13–0:33 | Place a phone or laptop’s built-in mic at ear height, measure with a rising tone and see how Auto calibrate compares candidates. |
| 0:33–0:50 | Hear three simulated sweeps. The gray outlines preview the level of each tone. Color follows the audio. |
| 0:50–1:12 | Read the room response chart, then zoom into 80 Hz to compare the target, measurement and estimated correction. |
| 1:12–1:45 | A gray dot previews a selected piano note. The same bass and melody keys light in both 14-second takes. The trace below measures energy near 480 Hz as a share of the sound at the seat. The boxy take deliberately exaggerates that ring. |
| 1:45–2:05 | Hear the same ten seconds of Fiddles McGinty first with Even balance, then with Gentler high notes. Listen for the edge of the fiddle. |
| 2:05–2:11 | Apply the filters once in the player. |
| 2:11–2:47 | Enter frequency, gain and Q on a phone, turn EQ on and return to the music. |

## Filter bench

The phone walkthrough uses two filters from the optimizer for the simulated room. The target comparison is a separate listening illustration. The illustrated high-note target scales the app’s curve by 2.5 in dB. The audio approximates that shape with shelves between its frequency anchors. Both takes replay the same phrase.

## Soundtrack

[Fiddles McGinty](https://incompetech.com/music/royalty-free/index.html?isrc=USUAN1400051), [Sneaky Snitch by Kevin MacLeod](https://incompetech.com/music/royalty-free/index.html?isrc=USUAN1100772) and [Gymnopédie No. 1 performed by Kevin MacLeod](https://incompetech.com/music/royalty-free/index.html?isrc=USUAN1100787) are used under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). The film excerpts, repeats, filters and levels the recording. The four-second measurement sweep is separate.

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
