# The People vs 130 Hz

A 48-second animated sound trial for Roomform. A bass note pleads its case, the sofa testifies, and the audience hears the evidence. The score is original. Garage funk opens the trial, plucked strings accompany the witness, and a synth ostinato leads into the tape comparison. Roomform’s four-second logarithmic sweep plays at 0:15.

## What the audience hears

At 0:29 and 0:35 the film repeats the same six-second performance, at the same track gain. A bell filter at 130 Hz (Q 1.8) changes from +9 dB to +1 dB. The cassette’s trace follows the actual soundtrack. This listening example is simulated. The earlier product screenshots show a separate example room.

## Rebuild

From this directory on macOS with Metal:

```sh
cargo run --release -- preview 0s
cargo run --release -- render -o Roomform-hackathon.mp4
```

The original stereo score is in media/people-vs-130.wav. Its instruments, arrangement and A/B filters are in tools/trial-score.rs.
