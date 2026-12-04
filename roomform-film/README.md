# Roomform hackathon ad

A 31-second, music-led spot for a widescreen presentation. A listener sits down, places a microphone, measures the room, picks a target and compares the correction. The room-response chart comes from Roomform’s example mode. The A/B switch applies an illustrative 6 dB cut at 130 Hz to the continuing soundtrack.

## Music

“Bossa Antigua” by Kevin MacLeod, from Roomform’s bundled playlist. The ad uses an excerpt with fades, a gain adjustment and an illustrative EQ change. [Original recording](https://incompetech.com/music/royalty-free/index.html?isrc=USUAN1700069) · [Creative Commons Attribution 4.0](https://creativecommons.org/licenses/by/4.0/).

## Preview and export

On macOS with Metal, from this directory:

```sh
cargo run --release -- preview 0s
cargo run --release -- render -o Roomform-hackathon.mp4
```

The shot timing and music mix are in `src/lib.rs`. The two room illustrations are in `src/room.rs`.
