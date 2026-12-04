# Roomform hackathon demo

A narrated 79-second landscape film for a live presentation. The opening and closing illustrations follow a listener from a sofa to a kitchen counter. The walkthrough uses captures from Roomform's example mode. The A/B passage is an original synthesized illustration of a bass change.

## Preview and export

On macOS with Metal, from this directory:

```sh
cargo run --release -- preview 0s
cargo run --release -- render -o Roomform-hackathon.mp4
```

The shot timing, embedded audio and screen captures are in `src/lib.rs`. The two room illustrations are in `src/room.rs`. The sweep is the app's four-second logarithmic probe. The voice is locally generated English narration. To recreate the simulated A/B audio, compile `tools/example-audio.rs` with rustc and run it from this directory.
